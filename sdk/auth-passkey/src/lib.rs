// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// SPDX-License-Identifier: Apache-2.0
//! # Passkey (WebAuthn) authentication for [`openstack_sdk`]
//!
//! This plugin implements FIDO2/WebAuthn passkey authentication against
//! OpenStack's Identity service (Keystone). It uses a cryptographic challenge-response
//! protocol where the authenticator (hardware security key or platform authenticator)
//! signs a challenge, proving possession of the private key.
//!
//! The flow is:
//! 1. Start authentication by sending the user ID to Keystone
//! 2. Receive a WebAuthn challenge from Keystone
//! 3. Present the challenge to the user's authenticator (e.g., YubiKey, Touch ID)
//! 4. Receive the signed response from the authenticator
//! 5. Finish authentication by sending the signed response to Keystone
//! 6. Receive an authenticated token

use async_trait::async_trait;

mod authenticator;
mod error;
mod finish;
mod start;
mod ui;

use secrecy::{ExposeSecret, SecretString};
use serde_json::{Value, json};

use openstack_sdk_auth_core::{
    Auth, AuthError, AuthPluginRegistration, AuthToken, AuthTokenScope, OpenStackAuthType,
    execute_auth_request,
};

pub use authenticator::with_authenticator;
pub use error::PasskeyError;
use finish::*;
use start::PasskeyAuthenticationStartResponse;

/// WebAuthn/Passkey authentication for OpenStack SDK.
///
/// Authenticates using FIDO2/WebAuthn passkeys (hardware security keys
/// and platform authenticators) via a challenge-response protocol.
pub struct WebAuthnAuthenticator;

// Submit the plugin to the registry at compile-time
static PLUGIN: WebAuthnAuthenticator = WebAuthnAuthenticator;
inventory::submit! {
    AuthPluginRegistration { method: &PLUGIN }
}
#[used]
pub static ANCHOR: WebAuthnAuthenticator = WebAuthnAuthenticator;

#[async_trait]
impl OpenStackAuthType for WebAuthnAuthenticator {
    fn get_supported_auth_methods(&self) -> Vec<&'static str> {
        vec!["v4passkey", "passkey"]
    }

    fn requirements(&self, _hints: Option<&Value>) -> Result<Value, AuthError> {
        Ok(json!({
            "type": "object",
            "required": ["user_id"],
            "properties": {
                "user_id": {
                    "type": "string",
                    "description": "User ID"
                },
            }
        }))
    }

    fn api_version(&self) -> (u8, u8) {
        (4, 0)
    }

    async fn auth(
        &self,
        http_client: &reqwest::Client,
        identity_url: &url::Url,
        values: &std::collections::HashMap<String, SecretString>,
        _scope: Option<&AuthTokenScope>,
        _hints: Option<&serde_json::Value>,
    ) -> Result<Auth, AuthError> {
        let user_id = values
            .get("user_id")
            .ok_or(PasskeyError::MissingAuthData)?
            .expose_secret();
        let auth_start_ep = identity_url
            .join("auth/passkey/start")
            .map_err(PasskeyError::from)?;

        let request = http_client
            .post(auth_start_ep)
            .json(&json!({"passkey": {"user_id": user_id}}))
            .build()?;

        let req: PasskeyAuthenticationStartResponse = execute_auth_request(http_client, request)
            .await?
            .json::<PasskeyAuthenticationStartResponse>()
            .await
            .map_err(PasskeyError::from)?;

        use webauthn_authenticator_rs::WebauthnAuthenticator;

        let challenge = req.try_into()?;
        let origin = identity_url.clone();
        // TODO: the url contains path, while authenticator may only want domain info
        let assertion = with_authenticator(move |auth| auth.do_authentication(origin, challenge))
            .await?
            .map_err(PasskeyError::from)?;
        let mut passkey_auth: AuthFinishRequestBuilder =
            AuthFinishRequestBuilder::try_from(assertion)?;

        let auth_finish_ep = identity_url
            .join("auth/passkey/finish")
            .map_err(PasskeyError::from)?;
        passkey_auth.user_id(user_id);

        let request = http_client
            .post(auth_finish_ep)
            .json(&passkey_auth.build().map_err(PasskeyError::from)?)
            .build()?;
        let response = execute_auth_request(http_client, request).await?;

        let auth_token = AuthToken::from_reqwest_response(response).await?;

        Ok(Auth::AuthToken(Box::new(auth_token)))
    }
}
