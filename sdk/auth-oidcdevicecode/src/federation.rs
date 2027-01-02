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
//! Device authorization against an external identity provider, whose token is
//! exchanged for a Keystone token through federation. The counterpart of
//! `v3oidcdeviceauthz` of `keystoneauth`.

use std::collections::HashMap;

use async_trait::async_trait;
use reqwest::Client;
use secrecy::{ExposeSecret, SecretString};
use serde_json::{Value, json};

use openstack_sdk_auth_core::auth_helper::{AuthHelper, Noop};
use openstack_sdk_auth_core::{
    Auth, AuthError, AuthPluginRegistration, AuthToken, AuthTokenScope, OAuth2Error, OAuth2Tokens,
    OpenStackAuthType, OpenStackOAuth2Flow, execute_auth_request,
};

use crate::{
    DeviceLogin, Discovery, Endpoints, TokenKind, device_login, discover, refresh_tokens, required,
    revoke_tokens, value,
};

const DEFAULT_SCOPE: &str = "openid profile";

/// Device authorization at an external identity provider, federated to
/// Keystone.
pub struct OidcDeviceAuthzAuthenticator;

static PLUGIN: OidcDeviceAuthzAuthenticator = OidcDeviceAuthzAuthenticator;
inventory::submit! {
    AuthPluginRegistration { method: &PLUGIN }
}

fn token_kind(values: &HashMap<String, SecretString>) -> Result<TokenKind, OAuth2Error> {
    match value(values, "access_token_type") {
        None | Some("access_token") => Ok(TokenKind::Access),
        Some("id_token") => Ok(TokenKind::Id),
        Some(other) => Err(OAuth2Error::InvalidResponse(format!(
            "unsupported `access_token_type` {other}, use `access_token` or `id_token`"
        ))),
    }
}

/// Configured endpoints take precedence over the discovery document.
async fn endpoints(
    http_client: &Client,
    values: &HashMap<String, SecretString>,
) -> Result<Endpoints, OAuth2Error> {
    let token = value(values, "access_token_endpoint").map(str::to_string);
    let device = value(values, "device_authorization_endpoint").map(str::to_string);
    let discovery = match value(values, "discovery_endpoint") {
        Some(url) => {
            let url = url::Url::parse(url)
                .map_err(|err| OAuth2Error::InvalidResponse(format!("discovery url: {err}")))?;
            Some(discover(http_client, url).await?)
        }
        None => None,
    };
    let (discovered_token, discovered_device, revocation) = match discovery {
        Some(Discovery {
            token_endpoint,
            device_authorization_endpoint,
            revocation_endpoint,
            userinfo_endpoint: _,
        }) => (
            token_endpoint,
            device_authorization_endpoint,
            revocation_endpoint,
        ),
        None => (None, None, None),
    };
    let missing = |name: &str| {
        OAuth2Error::InvalidResponse(format!(
            "set `{name}` or a `discovery_endpoint` which provides it"
        ))
    };
    Ok(Endpoints {
        token: token
            .or(discovered_token)
            .ok_or_else(|| missing("access_token_endpoint"))?,
        device_authorization: device
            .or(discovered_device)
            .ok_or_else(|| missing("device_authorization_endpoint"))?,
        revocation,
    })
}

#[async_trait]
impl OpenStackOAuth2Flow for OidcDeviceAuthzAuthenticator {
    fn credential_id(
        &self,
        _identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
    ) -> Result<String, OAuth2Error> {
        let provider = value(values, "discovery_endpoint")
            .or_else(|| value(values, "access_token_endpoint"))
            .ok_or_else(|| {
                OAuth2Error::InvalidResponse(
                    "set `discovery_endpoint` or `access_token_endpoint`".into(),
                )
            })?;
        Ok(format!(
            "{provider}#{}#{}",
            required(values, "client_id")?,
            value(values, "access_token_type").unwrap_or("access_token")
        ))
    }

    async fn login(
        &self,
        http_client: &Client,
        identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
        helper: &dyn AuthHelper,
    ) -> Result<OAuth2Tokens, OAuth2Error> {
        let login = DeviceLogin {
            kind: token_kind(values)?,
            endpoints: endpoints(http_client, values).await?,
            scope: value(values, "scope")
                .or_else(|| value(values, "openid_scope"))
                .unwrap_or(DEFAULT_SCOPE),
            code_challenge_method: value(values, "code_challenge_method"),
            credential_id: self.credential_id(identity_url, values)?,
        };
        device_login(http_client, values, helper, login).await
    }

    async fn refresh(
        &self,
        http_client: &Client,
        values: &HashMap<String, SecretString>,
        old: &OAuth2Tokens,
    ) -> Result<OAuth2Tokens, OAuth2Error> {
        refresh_tokens(http_client, values, old, token_kind(values)?).await
    }

    async fn revoke(
        &self,
        http_client: &Client,
        values: &HashMap<String, SecretString>,
        tokens: &OAuth2Tokens,
    ) -> Result<bool, OAuth2Error> {
        revoke_tokens(http_client, values, tokens).await
    }

    fn is_federated(&self) -> bool {
        true
    }

    async fn exchange(
        &self,
        http_client: &Client,
        identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
        token: &SecretString,
    ) -> Result<AuthToken, AuthError> {
        let missing = |err: OAuth2Error| AuthError::plugin(err);
        let endpoint = identity_url.join(&format!(
            "OS-FEDERATION/identity_providers/{}/protocols/{}/auth",
            required(values, "identity_provider").map_err(missing)?,
            required(values, "protocol").map_err(missing)?,
        ))?;
        let request = http_client
            .post(endpoint)
            .bearer_auth(token.expose_secret())
            .build()?;
        let response = execute_auth_request(http_client, request).await?;
        AuthToken::from_reqwest_response(response).await
    }
}

#[async_trait]
impl OpenStackAuthType for OidcDeviceAuthzAuthenticator {
    fn get_supported_auth_methods(&self) -> Vec<&'static str> {
        vec!["v3oidcdeviceauthz"]
    }

    fn requirements(&self, _hints: Option<&Value>) -> Result<Value, AuthError> {
        let string = |description: &str| json!({"type": "string", "description": description});
        Ok(json!({
            "type": "object",
            "required": ["identity_provider", "protocol", "client_id"],
            "properties": {
                "identity_provider": string("Identity Provider ID"),
                "protocol": string("Federation protocol (e.g., openid)"),
                "client_id": string("OAuth2 client ID"),
                "client_secret": {
                    "type": "string",
                    "format": "password",
                    "description": "OAuth2 client secret (confidential clients only)"
                },
                "discovery_endpoint": string("OpenID Connect discovery document URL"),
                "access_token_endpoint": string("Token endpoint, overrides discovery"),
                "device_authorization_endpoint":
                    string("Device authorization endpoint, overrides discovery"),
                "scope": string("OAuth2 scope, default `openid profile`"),
                "openid_scope": string("`keystoneauth` name of `scope`"),
                "access_token_type":
                    string("Token presented to Keystone: `access_token` or `id_token`"),
                "code_challenge_method": string("PKCE method: `S256` or `plain`"),
            }
        }))
    }

    fn api_version(&self) -> (u8, u8) {
        (3, 0)
    }

    /// Login without keeping the refresh token. The SDK uses [`Self::oauth2`]
    /// instead.
    async fn auth(
        &self,
        http_client: &Client,
        identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
        _scope: Option<&AuthTokenScope>,
        _hints: Option<&Value>,
    ) -> Result<Auth, AuthError> {
        let tokens = self
            .login(http_client, identity_url, values, &Noop::default())
            .await
            .map_err(AuthError::plugin)?;
        let token = self
            .exchange(http_client, identity_url, values, &tokens.access_token)
            .await?;
        Ok(Auth::AuthToken(Box::new(token)))
    }

    fn oauth2(&self) -> Option<&dyn OpenStackOAuth2Flow> {
        Some(self)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use httpmock::prelude::*;
    use openstack_sdk_auth_core::auth_helper::Noop;
    use openstack_sdk_auth_core::{OAuth2Error, OAuth2Tokens, find_auth_plugin};
    use secrecy::{ExposeSecret, SecretString};
    use serde_json::json;

    use super::*;

    fn values(server: &MockServer, extra: &[(&str, &str)]) -> HashMap<String, SecretString> {
        let mut values: HashMap<String, SecretString> = [
            ("identity_provider", "idp"),
            ("protocol", "openid"),
            ("client_id", "cli"),
        ]
        .iter()
        .chain(extra)
        .map(|(k, v)| (k.to_string(), SecretString::from(*v)))
        .collect();
        values
            .entry("access_token_endpoint".into())
            .or_insert_with(|| SecretString::from(server.url("/token")));
        values
            .entry("device_authorization_endpoint".into())
            .or_insert_with(|| SecretString::from(server.url("/device")));
        values
    }

    fn keystone() -> url::Url {
        url::Url::parse("http://ks/v3/").unwrap()
    }

    async fn device<'a>(server: &'a MockServer, must_contain: &str) -> httpmock::Mock<'a> {
        let must_contain = must_contain.to_string();
        server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/device")
                    .body_includes(must_contain);
                then.status(200).json_body(json!({
                    "device_code": "dc", "user_code": "CODE",
                    "verification_uri": "http://idp/device",
                    "expires_in": 60, "interval": 1,
                }));
            })
            .await
    }

    async fn token<'a>(
        server: &'a MockServer,
        must_contain: &str,
        body: serde_json::Value,
    ) -> httpmock::Mock<'a> {
        let must_contain = must_contain.to_string();
        server
            .mock_async(|when, then| {
                when.method(POST).path("/token").body_includes(must_contain);
                then.status(200).json_body(body);
            })
            .await
    }

    async fn login(values: &HashMap<String, SecretString>) -> Result<OAuth2Tokens, OAuth2Error> {
        PLUGIN
            .oauth2()
            .unwrap()
            .login(
                &reqwest::Client::new(),
                &keystone(),
                values,
                &Noop::default(),
            )
            .await
    }

    #[test]
    fn registered_under_the_keystoneauth_name() {
        let plugin = find_auth_plugin("v3oidcdeviceauthz").unwrap();
        assert!(plugin.oauth2().unwrap().is_federated());
        assert_eq!(plugin.api_version(), (3, 0));
        assert_eq!(
            plugin.requirements(None).unwrap()["required"],
            json!(["identity_provider", "protocol", "client_id"])
        );
    }

    #[tokio::test]
    async fn login_with_explicit_endpoints_uses_keystoneauth_scope() {
        let server = MockServer::start_async().await;
        let device = device(&server, "scope=openid+profile").await;
        token(
            &server,
            "device_code=dc",
            json!({"access_token": "at", "id_token": "idt", "refresh_token": "rt"}),
        )
        .await;

        let tokens = login(&values(&server, &[])).await.unwrap();

        device.assert_async().await;
        assert_eq!(tokens.access_token.expose_secret(), "at");
        assert_eq!(tokens.token_endpoint, server.url("/token"));
    }

    #[tokio::test]
    async fn keystoneauth_openid_scope_is_accepted() {
        assert!(PLUGIN.requirements(None).unwrap()["properties"]["openid_scope"].is_object());
        let server = MockServer::start_async().await;
        let keystoneauth = device(&server, "scope=openid+offline_access").await;
        token(&server, "device_code=dc", json!({"access_token": "at"})).await;

        let values = values(&server, &[("openid_scope", "openid offline_access")]);
        login(&values).await.unwrap();

        keystoneauth.assert_async().await;
    }

    #[tokio::test]
    async fn scope_wins_over_openid_scope() {
        let server = MockServer::start_async().await;
        let device = device(&server, "scope=mine").await;
        token(&server, "device_code=dc", json!({"access_token": "at"})).await;

        let values = values(&server, &[("scope", "mine"), ("openid_scope", "other")]);
        login(&values).await.unwrap();

        device.assert_async().await;
    }

    #[tokio::test]
    async fn id_token_can_be_selected() {
        let server = MockServer::start_async().await;
        device(&server, "client_id=cli").await;
        token(
            &server,
            "device_code=dc",
            json!({"access_token": "at", "id_token": "idt", "refresh_token": "rt"}),
        )
        .await;
        let values = values(&server, &[("access_token_type", "id_token")]);

        let tokens = login(&values).await.unwrap();
        assert_eq!(tokens.access_token.expose_secret(), "idt");

        // A refresh answer without id_token cannot be used: login again.
        token(
            &server,
            "grant_type=refresh_token",
            json!({"access_token": "at2", "refresh_token": "rt2"}),
        )
        .await;
        let res = PLUGIN
            .oauth2()
            .unwrap()
            .refresh(&reqwest::Client::new(), &values, &tokens)
            .await;
        assert!(matches!(res, Err(OAuth2Error::InvalidGrant(_))));
    }

    #[test]
    fn pkce_challenge_matches_rfc7636_example() {
        assert_eq!(
            crate::pkce_challenge("S256", "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk").unwrap(),
            "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM"
        );
        assert_eq!(crate::pkce_challenge("plain", "v").unwrap(), "v");
        assert!(crate::pkce_challenge("S512", "v").is_err());
    }

    #[tokio::test]
    async fn pkce_sends_challenge_and_verifier() {
        let server = MockServer::start_async().await;
        let device = device(&server, "code_challenge_method=S256").await;
        let token = token(&server, "code_verifier=", json!({"access_token": "at"})).await;

        login(&values(&server, &[("code_challenge_method", "S256")]))
            .await
            .unwrap();

        device.assert_async().await;
        token.assert_async().await;
    }

    #[tokio::test]
    async fn revoke_tells_whether_the_server_was_asked() {
        let server = MockServer::start_async().await;
        let values = values(&server, &[]);
        let tokens = OAuth2Tokens {
            credential_id: "c".into(),
            access_token: SecretString::from("at"),
            expires_at: 0,
            refresh_token: Some(SecretString::from("rt")),
            token_endpoint: server.url("/token"),
            revocation_endpoint: None,
            user: None,
            login_values: Default::default(),
            fresh_login: false,
        };
        let revoked = PLUGIN
            .oauth2()
            .unwrap()
            .revoke(&reqwest::Client::new(), &values, &tokens)
            .await
            .unwrap();
        assert!(!revoked);
    }

    #[tokio::test]
    async fn unapproved_code_is_not_polled_in_a_busy_loop() {
        let server = MockServer::start_async().await;
        server
            .mock_async(|when, then| {
                when.method(POST).path("/device");
                then.status(200).json_body(json!({
                    "device_code": "dc", "user_code": "CODE",
                    "verification_uri": "http://idp/device",
                    "expires_in": 2, "interval": 1,
                }));
            })
            .await;
        let pending = server
            .mock_async(|when, then| {
                when.method(POST).path("/token");
                then.status(400)
                    .json_body(json!({"error": "authorization_pending"}));
            })
            .await;

        let res = login(&values(&server, &[])).await;

        assert!(matches!(res, Err(OAuth2Error::ExpiredToken)));
        assert!(pending.calls_async().await <= 3);
    }
}
