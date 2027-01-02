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
//! OAuth2 Device Authorization Grant (RFC 8628).
//!
//! `v4oauth2devicecode` uses Keystone as authorization server,
//! `v3oidcdeviceauthz` an external one together with Keystone federation.

use std::collections::HashMap;
use std::time::Duration;

use async_trait::async_trait;
use base64::prelude::{BASE64_URL_SAFE_NO_PAD, Engine as _};
use reqwest::{Client, RequestBuilder, Response, StatusCode};
use ring::digest::{SHA256, digest};
use ring::rand::{SecureRandom, SystemRandom};
use secrecy::{ExposeSecret, SecretString};
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::time::{Instant, sleep};
use tracing::{debug, warn};

mod federation;
pub use federation::OidcDeviceAuthzAuthenticator;

use openstack_sdk_auth_core::auth_helper::{AuthHelper, Noop};
use openstack_sdk_auth_core::types::User;
use openstack_sdk_auth_core::{
    Auth, AuthError, AuthPluginRegistration, AuthTokenScope, BearerAuth, OAuth2Error, OAuth2Tokens,
    OpenStackAuthType, OpenStackOAuth2Flow,
};

const GRANT_DEVICE_CODE: &str = "urn:ietf:params:oauth:grant-type:device_code";
const DEFAULT_SCOPE: &str = "openid openstack:api";
const DEFAULT_LIFETIME: i64 = 300;

/// OAuth2 device authorization authentication.
pub struct OidcDeviceCodeAuthenticator;

static PLUGIN: OidcDeviceCodeAuthenticator = OidcDeviceCodeAuthenticator;
inventory::submit! {
    AuthPluginRegistration { method: &PLUGIN }
}
/// Keeps the plugin registration from being dropped by the linker.
#[used]
pub static ANCHOR: OidcDeviceCodeAuthenticator = OidcDeviceCodeAuthenticator;

#[derive(Deserialize)]
struct Discovery {
    token_endpoint: Option<String>,
    device_authorization_endpoint: Option<String>,
    revocation_endpoint: Option<String>,
    userinfo_endpoint: Option<String>,
}

#[derive(Deserialize)]
struct Userinfo {
    sub: String,
    preferred_username: Option<String>,
    name: Option<String>,
}

/// Longest wait between polls after connection problems.
const MAX_BACKOFF: Duration = Duration::from_secs(30);
/// Time reserved for the last poll of a device code.
const LAST_POLL_MARGIN: Duration = Duration::from_millis(500);

/// The endpoints one login talks to.
struct Endpoints {
    token: String,
    device_authorization: String,
    revocation: Option<String>,
}

#[derive(Deserialize)]
struct DeviceAuthorization {
    device_code: String,
    user_code: String,
    verification_uri: String,
    verification_uri_complete: Option<String>,
    expires_in: u64,
    interval: Option<u64>,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    id_token: Option<String>,
    refresh_token: Option<String>,
    expires_in: Option<i64>,
}

#[derive(Default, Deserialize)]
struct ErrorResponse {
    #[serde(default)]
    error: String,
    error_description: Option<String>,
}

fn value<'a>(values: &'a HashMap<String, SecretString>, key: &str) -> Option<&'a str> {
    values.get(key).map(|v| v.expose_secret())
}

fn required<'a>(
    values: &'a HashMap<String, SecretString>,
    key: &str,
) -> Result<&'a str, OAuth2Error> {
    value(values, key).ok_or_else(|| OAuth2Error::InvalidResponse(format!("`{key}` is not set")))
}

fn discovery_url(
    identity_url: &url::Url,
    values: &HashMap<String, SecretString>,
) -> Result<url::Url, OAuth2Error> {
    let url = match value(values, "discovery_endpoint") {
        Some(url) => url::Url::parse(url),
        None => identity_url.join(&format!(
            "oauth2/{}/.well-known/openid-configuration",
            required(values, "oauth2_domain_id")?
        )),
    };
    url.map_err(|err| OAuth2Error::InvalidResponse(format!("discovery url: {err}")))
}

/// `application/x-www-form-urlencoded` encoding, as RFC 6749 2.3.1 wants for
/// client credentials in the `Authorization: Basic` header.
fn form_encode(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

/// POST a form, authenticating the client when it has a secret.
fn post_form<'a>(
    http_client: &Client,
    endpoint: &str,
    mut params: Vec<(&'a str, &'a str)>,
    values: &'a HashMap<String, SecretString>,
) -> Result<RequestBuilder, OAuth2Error> {
    let client_id = required(values, "client_id")?;
    params.push(("client_id", client_id));
    let mut request = http_client.post(endpoint).form(&params);
    if let Some(secret) = value(values, "client_secret") {
        request = request.basic_auth(form_encode(client_id), Some(form_encode(secret)));
    }
    Ok(request)
}

async fn error_of(response: Response) -> (u16, ErrorResponse) {
    let status = response.status().as_u16();
    (status, response.json().await.unwrap_or_default())
}

fn to_error(status: u16, body: ErrorResponse) -> OAuth2Error {
    let error = printable(&match body.error_description {
        Some(description) => format!("{}: {description}", body.error),
        None => body.error.clone(),
    });
    match body.error.as_str() {
        "invalid_grant" => OAuth2Error::InvalidGrant(error),
        "access_denied" => OAuth2Error::AccessDenied,
        "expired_token" => OAuth2Error::ExpiredToken,
        _ => OAuth2Error::Server { status, error },
    }
}

/// Delay before the next poll, `None` when polling has to stop.
fn next_interval(current: Duration, status: u16, error: &str) -> Option<Duration> {
    let slower = current + Duration::from_secs(5);
    match error {
        "authorization_pending" => Some(current),
        "slow_down" => Some(slower),
        _ if status == StatusCode::TOO_MANY_REQUESTS.as_u16() || status >= 500 => Some(slower),
        _ => None,
    }
}

/// Which token of a token response is the credential.
#[derive(Clone, Copy)]
enum TokenKind {
    Access,
    Id,
}

fn tokens(
    response: TokenResponse,
    kind: TokenKind,
    credential_id: String,
    token_endpoint: String,
    revocation_endpoint: Option<String>,
) -> Result<OAuth2Tokens, OAuth2Error> {
    let token = match kind {
        TokenKind::Access => response.access_token,
        TokenKind::Id => response.id_token.ok_or_else(|| {
            OAuth2Error::InvalidResponse("no `id_token` in the token response".into())
        })?,
    };
    Ok(OAuth2Tokens {
        credential_id,
        access_token: SecretString::from(token),
        expires_at: jiff::Timestamp::now()
            .as_second()
            .saturating_add(response.expires_in.unwrap_or(DEFAULT_LIFETIME)),
        refresh_token: response.refresh_token.map(SecretString::from),
        token_endpoint,
        revocation_endpoint,
        user: None,
        login_values: Default::default(),
        fresh_login: false,
    })
}

/// Who logged in. The login does not depend on the answer.
async fn userinfo(http_client: &Client, endpoint: &str, token: &SecretString) -> Option<User> {
    let response = http_client
        .get(endpoint)
        .bearer_auth(token.expose_secret())
        .send()
        .await
        .and_then(Response::error_for_status);
    let info: Userinfo = match response {
        Ok(response) => response.json().await,
        Err(err) => Err(err),
    }
    .inspect_err(|err| warn!("Cannot determine the user: {err}"))
    .ok()?;
    Some(User {
        name: info
            .preferred_username
            .or(info.name)
            .unwrap_or_else(|| info.sub.clone()),
        id: info.sub,
        domain: None,
        password_expires_at: None,
    })
}

/// The user named by a JWT access token, opaque tokens name nobody. The
/// signature is not verified: the ID is only used in requests which the server
/// authorizes with the token itself.
fn subject(token: &SecretString) -> Option<User> {
    #[derive(Deserialize)]
    struct Claims {
        sub: String,
    }
    let payload = token.expose_secret().split('.').nth(1)?;
    let payload = BASE64_URL_SAFE_NO_PAD.decode(payload).ok()?;
    let claims: Claims = serde_json::from_slice(&payload).ok()?;
    Some(User {
        name: claims.sub.clone(),
        id: claims.sub,
        domain: None,
        password_expires_at: None,
    })
}

/// Server provided text must not control the terminal.
fn printable(value: &str) -> String {
    value.chars().filter(|c| !c.is_control()).collect()
}

async fn discover(http_client: &Client, url: url::Url) -> Result<Discovery, OAuth2Error> {
    let response = http_client.get(url).send().await?;
    if !response.status().is_success() {
        let (status, body) = error_of(response).await;
        return Err(to_error(status, body));
    }
    Ok(response.json().await?)
}

/// PKCE code challenge (RFC 7636) of the verifier.
fn pkce_challenge(method: &str, verifier: &str) -> Result<String, OAuth2Error> {
    match method {
        "plain" => Ok(verifier.to_string()),
        "S256" => Ok(BASE64_URL_SAFE_NO_PAD.encode(digest(&SHA256, verifier.as_bytes()))),
        other => Err(OAuth2Error::InvalidResponse(format!(
            "unsupported `code_challenge_method` {other}, use `S256` or `plain`"
        ))),
    }
}

fn pkce_verifier() -> Result<String, OAuth2Error> {
    let mut bytes = [0u8; 32];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| std::io::Error::other("no random number generator"))?;
    Ok(BASE64_URL_SAFE_NO_PAD.encode(bytes))
}

/// What to ask for in a device authorization.
struct DeviceLogin<'a> {
    endpoints: Endpoints,
    scope: &'a str,
    code_challenge_method: Option<&'a str>,
    kind: TokenKind,
    credential_id: String,
}

/// Start the device authorization, show the code and poll until the user has
/// approved it.
async fn device_login(
    http_client: &Client,
    values: &HashMap<String, SecretString>,
    helper: &dyn AuthHelper,
    login: DeviceLogin<'_>,
) -> Result<OAuth2Tokens, OAuth2Error> {
    let DeviceLogin {
        endpoints,
        scope,
        code_challenge_method,
        kind,
        credential_id,
    } = login;
    let pkce = match code_challenge_method {
        Some(method) => {
            let verifier = pkce_verifier()?;
            let challenge = pkce_challenge(method, &verifier)?;
            Some((method, challenge, verifier))
        }
        None => None,
    };

    let mut params = vec![("scope", scope)];
    if let Some((method, challenge, _)) = &pkce {
        params.push(("code_challenge_method", method));
        params.push(("code_challenge", challenge));
    }
    let response = post_form(http_client, &endpoints.device_authorization, params, values)?
        .send()
        .await?;
    if !response.status().is_success() {
        let (status, body) = error_of(response).await;
        return Err(to_error(status, body));
    }
    let device: DeviceAuthorization = response.json().await?;
    // The code is always shown, so that the user can compare it with the
    // one on the page opened through the complete URL.
    let mut message = format!(
        "To log in open {} and enter the code {}",
        printable(&device.verification_uri),
        printable(&device.user_code)
    );
    if let Some(url) = &device.verification_uri_complete {
        message.push_str(&format!("\nor open {}", printable(url)));
    }
    helper.show_message(&message);

    let deadline = Instant::now() + Duration::from_secs(device.expires_in);
    let mut interval = Duration::from_secs(device.interval.unwrap_or(5).max(1));
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(OAuth2Error::ExpiredToken);
        }
        // The last poll happens when the code is about to expire.
        let wait = left.saturating_sub(LAST_POLL_MARGIN);
        let last = interval >= wait;
        sleep(interval.min(wait)).await;
        let mut params = vec![
            ("grant_type", GRANT_DEVICE_CODE),
            ("device_code", device.device_code.as_str()),
        ];
        if let Some((_, _, verifier)) = &pkce {
            params.push(("code_verifier", verifier));
        }
        let sent = post_form(http_client, &endpoints.token, params, values)?
            .send()
            .await;
        let response = match sent {
            Ok(response) => response,
            // RFC 8628 3.5: back off on connection problems.
            Err(err) => {
                debug!("Polling for the token failed: {err}");
                if last {
                    return Err(OAuth2Error::ExpiredToken);
                }
                interval = (interval * 2).min(MAX_BACKOFF).max(interval);
                continue;
            }
        };
        if response.status().is_success() {
            return tokens(
                response.json().await?,
                kind,
                credential_id,
                endpoints.token,
                endpoints.revocation,
            );
        }
        let (status, body) = error_of(response).await;
        match next_interval(interval, status, &body.error) {
            Some(_) if last => return Err(OAuth2Error::ExpiredToken),
            Some(next) => interval = next,
            None => return Err(to_error(status, body)),
        }
    }
}

async fn refresh_tokens(
    http_client: &Client,
    values: &HashMap<String, SecretString>,
    old: &OAuth2Tokens,
    kind: TokenKind,
) -> Result<OAuth2Tokens, OAuth2Error> {
    let refresh_token = old
        .refresh_token
        .as_ref()
        .ok_or(OAuth2Error::LoginRequired)?
        .expose_secret();
    let response = post_form(
        http_client,
        &old.token_endpoint,
        vec![
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ],
        values,
    )?
    .send()
    .await?;
    if !response.status().is_success() {
        let (status, body) = error_of(response).await;
        return Err(to_error(status, body));
    }
    let response: TokenResponse = response.json().await?;
    // Providers may omit the id token on refresh, only a login helps then.
    if matches!(kind, TokenKind::Id) && response.id_token.is_none() {
        return Err(OAuth2Error::InvalidGrant(
            "refresh returned no `id_token`".into(),
        ));
    }
    let mut new = tokens(
        response,
        kind,
        old.credential_id.clone(),
        old.token_endpoint.clone(),
        old.revocation_endpoint.clone(),
    )?;
    new.user = old.user.clone();
    new.login_values = old.login_values.clone();
    // Servers without rotation keep the old refresh token valid.
    if new.refresh_token.is_none() {
        new.refresh_token = old.refresh_token.clone();
    }
    Ok(new)
}

async fn revoke_tokens(
    http_client: &Client,
    values: &HashMap<String, SecretString>,
    tokens: &OAuth2Tokens,
) -> Result<bool, OAuth2Error> {
    let Some(refresh_token) = &tokens.refresh_token else {
        return Ok(true);
    };
    let Some(endpoint) = &tokens.revocation_endpoint else {
        warn!("No revocation endpoint: the refresh token stays valid until it expires");
        return Ok(false);
    };
    let response = post_form(
        http_client,
        endpoint,
        vec![
            ("token", refresh_token.expose_secret()),
            ("token_type_hint", "refresh_token"),
        ],
        values,
    )?
    .send()
    .await?;
    if !response.status().is_success() {
        let (status, body) = error_of(response).await;
        return Err(to_error(status, body));
    }
    Ok(true)
}

#[async_trait]
impl OpenStackOAuth2Flow for OidcDeviceCodeAuthenticator {
    fn credential_id(
        &self,
        identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
    ) -> Result<String, OAuth2Error> {
        Ok(format!(
            "{}#{}",
            discovery_url(identity_url, values)?,
            required(values, "client_id")?
        ))
    }

    async fn login(
        &self,
        http_client: &Client,
        identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
        helper: &dyn AuthHelper,
    ) -> Result<OAuth2Tokens, OAuth2Error> {
        let discovery = discover(http_client, discovery_url(identity_url, values)?).await?;
        let missing = |name: &str| OAuth2Error::InvalidResponse(format!("no `{name}` discovered"));
        let userinfo_endpoint = discovery.userinfo_endpoint;
        let login = DeviceLogin {
            endpoints: Endpoints {
                token: discovery
                    .token_endpoint
                    .ok_or_else(|| missing("token_endpoint"))?,
                device_authorization: discovery
                    .device_authorization_endpoint
                    .ok_or_else(|| missing("device_authorization_endpoint"))?,
                revocation: discovery.revocation_endpoint,
            },
            scope: value(values, "scope").unwrap_or(DEFAULT_SCOPE),
            code_challenge_method: None,
            kind: TokenKind::Access,
            credential_id: self.credential_id(identity_url, values)?,
        };
        let mut tokens = device_login(http_client, values, helper, login).await?;
        if let Some(endpoint) = userinfo_endpoint {
            tokens.user = userinfo(http_client, &endpoint, &tokens.access_token).await;
        }
        if tokens.user.is_none() {
            tokens.user = subject(&tokens.access_token);
        }
        Ok(tokens)
    }

    async fn refresh(
        &self,
        http_client: &Client,
        values: &HashMap<String, SecretString>,
        old: &OAuth2Tokens,
    ) -> Result<OAuth2Tokens, OAuth2Error> {
        refresh_tokens(http_client, values, old, TokenKind::Access).await
    }

    async fn revoke(
        &self,
        http_client: &Client,
        values: &HashMap<String, SecretString>,
        tokens: &OAuth2Tokens,
    ) -> Result<bool, OAuth2Error> {
        revoke_tokens(http_client, values, tokens).await
    }
}

#[async_trait]
impl OpenStackAuthType for OidcDeviceCodeAuthenticator {
    fn get_supported_auth_methods(&self) -> Vec<&'static str> {
        vec!["v4oauth2devicecode", "oauth2devicecode"]
    }

    fn requirements(&self, _hints: Option<&Value>) -> Result<Value, AuthError> {
        Ok(json!({
            "type": "object",
            "required": ["oauth2_domain_id", "client_id"],
            "properties": {
                "oauth2_domain_id": {
                    "type": "string",
                    "description": "ID of the domain providing the OAuth2 authorization server"
                },
                "client_id": {
                    "type": "string",
                    "description": "OAuth2 client ID"
                },
                "client_secret": {
                    "type": "string",
                    "format": "password",
                    "description": "OAuth2 client secret (confidential clients only)"
                },
                "scope": {
                    "type": "string",
                    "description": "OAuth2 scope, default `openid openstack:api`"
                },
                "discovery_endpoint": {
                    "type": "string",
                    "description": "Discovery document URL, if not the Keystone default"
                },
            }
        }))
    }

    fn api_version(&self) -> (u8, u8) {
        (4, 0)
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
        Ok(Auth::Bearer(Box::new(BearerAuth {
            token: tokens.access_token,
            expires_at: tokens.expires_at,
            target: None,
            user: tokens.user,
        })))
    }

    fn oauth2(&self) -> Option<&dyn OpenStackOAuth2Flow> {
        Some(self)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use async_trait::async_trait;
    use httpmock::prelude::*;
    use openstack_sdk_auth_core::auth_helper::{AuthHelper, AuthHelperError};
    use secrecy::{ExposeSecret, SecretString};
    use serde_json::json;

    use super::*;

    #[derive(Clone, Default)]
    struct Screen(Arc<Mutex<String>>);

    #[async_trait]
    impl AuthHelper for Screen {
        fn clone_box(&self) -> Box<dyn AuthHelper> {
            Box::new(self.clone())
        }
        fn show_message(&self, message: &str) {
            self.0.lock().unwrap().push_str(message);
        }
        async fn get(&self, _: String, _: Option<String>) -> Result<String, AuthHelperError> {
            Err(AuthHelperError::NotSupported)
        }
        async fn get_secret(
            &self,
            _: String,
            _: Option<String>,
        ) -> Result<SecretString, AuthHelperError> {
            Err(AuthHelperError::NotSupported)
        }
    }

    fn values(extra: &[(&str, &str)]) -> HashMap<String, SecretString> {
        [("oauth2_domain_id", "dom"), ("client_id", "cli")]
            .iter()
            .chain(extra)
            .map(|(k, v)| (k.to_string(), SecretString::from(*v)))
            .collect()
    }

    fn identity_url(server: &MockServer) -> url::Url {
        url::Url::parse(&server.url("/v4/")).unwrap()
    }

    async fn discovery(server: &MockServer) {
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v4/oauth2/dom/.well-known/openid-configuration");
                then.status(200).json_body(json!({
                    "token_endpoint": server.url("/token"),
                    "device_authorization_endpoint": server.url("/device"),
                    "revocation_endpoint": server.url("/revoke"),
                }));
            })
            .await;
    }

    async fn device(server: &MockServer, expires_in: u32) {
        server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/device")
                    .form_urlencoded_tuple("client_id", "cli")
                    .form_urlencoded_tuple("scope", "openid openstack:api");
                then.status(200).json_body(json!({
                    "device_code": "dc",
                    "user_code": "ABCD-EFGH",
                    "verification_uri": "http://ks/device",
                    "verification_uri_complete": "http://ks/device?user_code=ABCD-EFGH",
                    "expires_in": expires_in,
                    "interval": 1,
                }));
            })
            .await;
    }

    async fn token_reply<'a>(
        server: &'a MockServer,
        status: u16,
        body: serde_json::Value,
    ) -> httpmock::Mock<'a> {
        server
            .mock_async(|when, then| {
                when.method(POST).path("/token");
                then.status(status).json_body(body);
            })
            .await
    }

    fn success() -> serde_json::Value {
        json!({"access_token": "at", "refresh_token": "rt", "expires_in": 900})
    }

    async fn login(server: &MockServer) -> (Result<OAuth2Tokens, OAuth2Error>, String) {
        let screen = Screen::default();
        let res = PLUGIN
            .login(
                &reqwest::Client::new(),
                &identity_url(server),
                &values(&[]),
                &screen,
            )
            .await;
        let text = screen.0.lock().unwrap().clone();
        (res, text)
    }

    #[tokio::test]
    async fn login_shows_code_waits_while_pending_and_returns_tokens() {
        let server = MockServer::start_async().await;
        discovery(&server).await;
        device(&server, 600).await;
        let pending = token_reply(&server, 400, json!({"error": "authorization_pending"})).await;
        let approve = async {
            while pending.calls_async().await == 0 {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            pending.delete_async().await;
            token_reply(&server, 200, success()).await;
        };

        let ((res, shown), ()) = tokio::join!(login(&server), approve);

        let tokens = res.unwrap();
        assert_eq!(tokens.access_token.expose_secret(), "at");
        assert_eq!(tokens.refresh_token.unwrap().expose_secret(), "rt");
        assert_eq!(tokens.token_endpoint, server.url("/token"));
        assert!(shown.contains("ABCD-EFGH"));
        assert!(shown.contains("http://ks/device"));
    }

    #[tokio::test]
    async fn login_reports_denial_and_expiry() {
        for (code, denied) in [("access_denied", true), ("expired_token", false)] {
            let server = MockServer::start_async().await;
            discovery(&server).await;
            device(&server, 600).await;
            token_reply(&server, 400, json!({ "error": code })).await;
            match login(&server).await.0 {
                Err(OAuth2Error::AccessDenied) => assert!(denied),
                Err(OAuth2Error::ExpiredToken) => assert!(!denied),
                other => panic!("unexpected {:?}", other.map(|_| ())),
            }
        }
    }

    #[tokio::test]
    async fn login_stops_when_the_code_lifetime_is_over() {
        let server = MockServer::start_async().await;
        discovery(&server).await;
        device(&server, 1).await;
        token_reply(&server, 400, json!({"error": "authorization_pending"})).await;
        assert!(matches!(
            login(&server).await.0,
            Err(OAuth2Error::ExpiredToken)
        ));
    }

    #[test]
    fn polling_backs_off() {
        let s = Duration::from_secs;
        assert_eq!(
            next_interval(s(5), 400, "authorization_pending"),
            Some(s(5))
        );
        assert_eq!(next_interval(s(5), 400, "slow_down"), Some(s(10)));
        assert_eq!(next_interval(s(5), 429, "invalid_request"), Some(s(10)));
        assert_eq!(
            next_interval(s(5), 503, "temporarily_unavailable"),
            Some(s(10))
        );
        assert_eq!(next_interval(s(5), 400, "invalid_client"), None);
    }

    fn stored(server: &MockServer) -> OAuth2Tokens {
        OAuth2Tokens {
            credential_id: "id".into(),
            access_token: SecretString::from("old"),
            expires_at: 0,
            refresh_token: Some(SecretString::from("rt-old")),
            token_endpoint: server.url("/token"),
            revocation_endpoint: Some(server.url("/revoke")),
            user: None,
            login_values: Default::default(),
            fresh_login: false,
        }
    }

    #[tokio::test]
    async fn refresh_rotates_the_token_and_does_not_send_scope() {
        let server = MockServer::start_async().await;
        let mock = server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/token")
                    .body("grant_type=refresh_token&refresh_token=rt-old&client_id=cli");
                then.status(200).json_body(success());
            })
            .await;
        let tokens = PLUGIN
            .refresh(&reqwest::Client::new(), &values(&[]), &stored(&server))
            .await
            .unwrap();
        mock.assert_async().await;
        assert_eq!(tokens.refresh_token.unwrap().expose_secret(), "rt");
        assert_eq!(tokens.credential_id, "id");
        assert_eq!(tokens.revocation_endpoint, Some(server.url("/revoke")),);
    }

    #[tokio::test]
    async fn confidential_client_authenticates_with_basic() {
        let server = MockServer::start_async().await;
        let mock = server
            .mock_async(|when, then| {
                // base64("cli:s3cr%2Ft")
                when.method(POST)
                    .path("/token")
                    .header("authorization", "Basic Y2xpOnMzY3IlMkZ0");
                then.status(200).json_body(success());
            })
            .await;
        PLUGIN
            .refresh(
                &reqwest::Client::new(),
                &values(&[("client_secret", "s3cr/t")]),
                &stored(&server),
            )
            .await
            .unwrap();
        mock.assert_async().await;
    }

    #[tokio::test]
    async fn refresh_errors_distinguish_dead_grant_from_outage() {
        for (status, code, dead) in [
            (400, "invalid_grant", true),
            (503, "temporarily_unavailable", false),
        ] {
            let server = MockServer::start_async().await;
            token_reply(&server, status, json!({ "error": code })).await;
            let res = PLUGIN
                .refresh(&reqwest::Client::new(), &values(&[]), &stored(&server))
                .await;
            assert_eq!(matches!(res, Err(OAuth2Error::InvalidGrant(_))), dead);
            assert!(res.is_err());
        }
    }

    #[tokio::test]
    async fn revoke_sends_the_refresh_token() {
        let server = MockServer::start_async().await;
        let mock = server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/revoke")
                    .form_urlencoded_tuple("token", "rt-old")
                    .form_urlencoded_tuple("token_type_hint", "refresh_token");
                then.status(200);
            })
            .await;
        PLUGIN
            .revoke(&reqwest::Client::new(), &values(&[]), &stored(&server))
            .await
            .unwrap();
        mock.assert_async().await;
    }

    #[test]
    fn registered_as_oauth2_plugin() {
        let plugin = openstack_sdk_auth_core::find_auth_plugin("v4oauth2devicecode").unwrap();
        assert!(plugin.oauth2().is_some());
        assert_eq!(
            plugin.requirements(None).unwrap()["required"],
            json!(["oauth2_domain_id", "client_id"])
        );
    }

    async fn userinfo(server: &MockServer, status: u16, body: serde_json::Value) {
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v4/oauth2/dom/.well-known/openid-configuration");
                then.status(200).json_body(json!({
                    "token_endpoint": server.url("/token"),
                    "device_authorization_endpoint": server.url("/device"),
                    "userinfo_endpoint": server.url("/userinfo"),
                }));
            })
            .await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/userinfo")
                    .header("authorization", "Bearer at");
                then.status(status).json_body(body);
            })
            .await;
    }

    async fn logged_in_user(status: u16, body: serde_json::Value) -> Option<(String, String)> {
        let server = MockServer::start_async().await;
        userinfo(&server, status, body).await;
        device(&server, 60).await;
        token_reply(&server, 200, success()).await;
        let (res, _) = login(&server).await;
        res.unwrap().user.map(|u| (u.id, u.name))
    }

    #[tokio::test]
    async fn login_learns_the_user_from_userinfo() {
        let user = |id: &str, name: &str| Some((id.to_string(), name.to_string()));
        assert_eq!(
            logged_in_user(200, json!({"sub": "u1", "preferred_username": "alice"})).await,
            user("u1", "alice")
        );
        // Without the `profile` scope there is only the id.
        assert_eq!(
            logged_in_user(200, json!({"sub": "u1"})).await,
            user("u1", "u1")
        );
        assert_eq!(logged_in_user(403, json!({})).await, None);
    }

    #[tokio::test]
    async fn refresh_keeps_the_user() {
        let server = MockServer::start_async().await;
        token_reply(&server, 200, success()).await;
        let old = OAuth2Tokens {
            credential_id: "c".into(),
            access_token: SecretString::from("old"),
            expires_at: 0,
            refresh_token: Some(SecretString::from("rt")),
            token_endpoint: server.url("/token"),
            revocation_endpoint: None,
            user: Some(User {
                id: "u1".into(),
                name: "alice".into(),
                ..Default::default()
            }),
            login_values: Default::default(),
            fresh_login: false,
        };
        let new = PLUGIN
            .refresh(&reqwest::Client::new(), &values(&[]), &old)
            .await
            .unwrap();
        assert_eq!(new.user.map(|u| u.id).as_deref(), Some("u1"));
    }

    #[test]
    fn server_errors_cannot_control_the_terminal() {
        let err = to_error(
            400,
            ErrorResponse {
                error: "bad\u{1b}[2J".into(),
                error_description: Some("x\u{1b}]0;title\u{7}y".into()),
            },
        );
        assert!(!err.to_string().chars().any(char::is_control), "{err}");
    }

    #[tokio::test]
    async fn last_poll_happens_within_the_code_lifetime() {
        let server = MockServer::start_async().await;
        discovery(&server).await;
        server
            .mock_async(|when, then| {
                when.method(POST).path("/device");
                then.status(200).json_body(json!({
                    "device_code": "dc", "user_code": "C",
                    "verification_uri": "http://ks/device",
                    "expires_in": 2, "interval": 5,
                }));
            })
            .await;
        token_reply(&server, 200, success()).await;

        let (res, _) = login(&server).await;

        assert!(res.is_ok(), "{:?}", res.err());
    }

    #[tokio::test]
    async fn user_id_comes_from_the_access_token_without_userinfo() {
        let server = MockServer::start_async().await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v4/oauth2/dom/.well-known/openid-configuration");
                then.status(200).json_body(json!({
                    "token_endpoint": server.url("/token"),
                    "device_authorization_endpoint": server.url("/device"),
                }));
            })
            .await;
        device(&server, 60).await;
        let jwt = format!(
            "e30.{}.sig",
            BASE64_URL_SAFE_NO_PAD.encode(r#"{"sub":"u1"}"#)
        );
        let mut body = success();
        body["access_token"] = json!(jwt);
        token_reply(&server, 200, body).await;

        let (res, _) = login(&server).await;

        assert_eq!(res.unwrap().user.map(|u| u.id).as_deref(), Some("u1"));
    }
}
