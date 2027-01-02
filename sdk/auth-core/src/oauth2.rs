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
//! OAuth2 bearer authentication with refresh tokens.

use async_trait::async_trait;
use http::{HeaderMap, HeaderName, HeaderValue};
use reqwest::Client;
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize, Serializer};
use std::collections::{BTreeMap, HashMap};
use thiserror::Error;

use crate::auth_helper::AuthHelper;
use crate::types::User;
use crate::{AuthError, AuthToken};

/// The target a bearer authenticated request acts on (`OpenStack-Target`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RequestTarget {
    /// A project, by id.
    Project(String),
    /// A domain, by id.
    Domain(String),
    /// The whole system.
    System,
}

impl RequestTarget {
    /// The value as an RFC 8941 dictionary.
    fn header_value(&self) -> String {
        let quote = |v: &str| v.replace('\\', "\\\\").replace('"', "\\\"");
        match self {
            Self::Project(id) => format!("project=\"{}\"", quote(id)),
            Self::Domain(id) => format!("domain=\"{}\"", quote(id)),
            Self::System => "system-scope=\"all\"".into(),
        }
    }
}

/// OAuth2 access token presented as `Authorization: Bearer`.
#[derive(Clone)]
pub struct BearerAuth {
    /// The access token.
    pub token: SecretString,
    /// Expiration of the access token (unix timestamp).
    pub expires_at: i64,
    /// What the requests act on.
    pub target: Option<RequestTarget>,
    /// Who the token belongs to.
    pub user: Option<User>,
}

impl BearerAuth {
    /// Add the `Authorization` and `OpenStack-Target` headers.
    pub fn set_header(&self, headers: &mut HeaderMap<HeaderValue>) -> Result<(), AuthError> {
        let mut value = HeaderValue::from_str(&format!("Bearer {}", self.token.expose_secret()))?;
        value.set_sensitive(true);
        headers.insert(http::header::AUTHORIZATION, value);
        if let Some(target) = &self.target {
            headers.insert(
                HeaderName::from_static("openstack-target"),
                HeaderValue::from_str(&target.header_value())?,
            );
        }
        Ok(())
    }
}

fn serialize_secret<S: Serializer>(secret: &SecretString, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(secret.expose_secret())
}

fn serialize_opt_secret<S: Serializer>(
    secret: &Option<SecretString>,
    s: S,
) -> Result<S::Ok, S::Error> {
    match secret {
        Some(v) => s.serialize_some(v.expose_secret()),
        None => s.serialize_none(),
    }
}

/// Tokens of one OAuth2 login, as persisted between runs.
#[derive(Clone, Deserialize, Serialize)]
pub struct OAuth2Tokens {
    /// Identifies the authorization server and client the tokens were issued to.
    pub credential_id: String,
    /// Access token.
    #[serde(serialize_with = "serialize_secret")]
    pub access_token: SecretString,
    /// Expiration of the access token (unix timestamp).
    pub expires_at: i64,
    /// Refresh token.
    #[serde(serialize_with = "serialize_opt_secret")]
    pub refresh_token: Option<SecretString>,
    /// Token endpoint.
    pub token_endpoint: String,
    /// Revocation endpoint (RFC 7009).
    pub revocation_endpoint: Option<String>,
    /// Who logged in, when the authorization server tells.
    #[serde(default)]
    pub user: Option<User>,
    /// Non secret settings of the login, which may have been typed in.
    #[serde(default)]
    pub login_values: BTreeMap<String, String>,
    /// Issued by a login of this very call. Never saved.
    #[serde(skip)]
    pub fresh_login: bool,
}

/// OAuth2 error.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum OAuth2Error {
    /// The grant (refresh token or device code) is no longer usable.
    #[error("the grant is invalid, expired or revoked: {0}")]
    InvalidGrant(String),

    /// The user has to log in, which is not possible without interaction.
    #[error("interactive login is required")]
    LoginRequired,

    /// The configured scope cannot be expressed as request target.
    #[error("OAuth2 authentication requires `{0}`, a name cannot be used")]
    TargetIdRequired(&'static str),

    /// The user denied the authorization.
    #[error("authorization was denied")]
    AccessDenied,

    /// The device code expired before the user approved it.
    #[error("the login was not approved in time")]
    ExpiredToken,

    /// The authorization server returned an error.
    #[error("authorization server error (status {status}): {error}")]
    Server {
        /// HTTP status.
        status: u16,
        /// OAuth2 `error` with its description.
        error: String,
    },

    /// The authorization server response cannot be used.
    #[error("invalid authorization server response: {0}")]
    InvalidResponse(String),

    /// HTTP error.
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),

    /// Reading or writing the token store failed.
    #[error("token store error: {0}")]
    Store(#[from] std::io::Error),
}

/// OAuth2 protocol side of an auth plugin. Storage is handled by the SDK.
#[async_trait]
pub trait OpenStackOAuth2Flow: Send + Sync {
    /// Identifier of the authorization server and client the config points to.
    fn credential_id(
        &self,
        identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
    ) -> Result<String, OAuth2Error>;

    /// Interactive login.
    async fn login(
        &self,
        http_client: &Client,
        identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
        helper: &dyn AuthHelper,
    ) -> Result<OAuth2Tokens, OAuth2Error>;

    /// Redeem the refresh token.
    async fn refresh(
        &self,
        http_client: &Client,
        values: &HashMap<String, SecretString>,
        tokens: &OAuth2Tokens,
    ) -> Result<OAuth2Tokens, OAuth2Error>;

    /// Revoke the tokens at the authorization server. `false` when a refresh
    /// token stays valid because the server offers no revocation.
    async fn revoke(
        &self,
        http_client: &Client,
        values: &HashMap<String, SecretString>,
        tokens: &OAuth2Tokens,
    ) -> Result<bool, OAuth2Error>;

    /// `true` when the cloud APIs do not accept the token: it has to be traded
    /// for a Keystone token with [`Self::exchange`].
    fn is_federated(&self) -> bool {
        false
    }

    /// Trade the token for an unscoped Keystone token.
    async fn exchange(
        &self,
        _http_client: &Client,
        _identity_url: &url::Url,
        _values: &HashMap<String, SecretString>,
        _token: &SecretString,
    ) -> Result<AuthToken, AuthError> {
        Err(AuthError::plugin(OAuth2Error::InvalidResponse(
            "this auth method has no token exchange".into(),
        )))
    }
}

#[cfg(test)]
mod tests {
    use http::HeaderMap;
    use secrecy::SecretString;

    use crate::{Auth, BearerAuth, RequestTarget};

    fn headers(target: Option<RequestTarget>) -> HeaderMap {
        let auth = Auth::Bearer(Box::new(BearerAuth {
            token: SecretString::from("jwt"),
            expires_at: 0,
            target,
            user: None,
        }));
        let mut headers = HeaderMap::new();
        auth.set_header(&mut headers).unwrap();
        headers
    }

    #[test]
    fn bearer_sets_sensitive_authorization_header_only() {
        let headers = headers(None);
        assert_eq!(headers["authorization"], "Bearer jwt");
        assert!(headers["authorization"].is_sensitive());
        assert!(!headers.contains_key("openstack-target"));
        assert!(!headers.contains_key("x-auth-token"));
    }

    #[test]
    fn target_is_sent_as_structured_dictionary() {
        for (target, expected) in [
            (RequestTarget::Project("p1".into()), r#"project="p1""#),
            (RequestTarget::Domain("d1".into()), r#"domain="d1""#),
            (RequestTarget::System, r#"system-scope="all""#),
            (
                RequestTarget::Project(r#"a"b\c"#.into()),
                r#"project="a\"b\\c""#,
            ),
        ] {
            assert_eq!(headers(Some(target))["openstack-target"], expected);
        }
    }
}
