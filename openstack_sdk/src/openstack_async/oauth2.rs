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
//! Sessions of OAuth2 auth methods. With Keystone as authorization server the
//! access token is sent as bearer, the scope as request target. Federated
//! methods trade the token of an external provider for a Keystone token, which
//! is used as usual.

use std::collections::{BTreeMap, HashMap};
use std::time::{Duration, UNIX_EPOCH};

use async_trait::async_trait;
use secrecy::SecretString;
use serde::Deserialize;
use tracing::warn;

use openstack_sdk_auth_core::{
    Auth, AuthError, AuthTokenScope, BearerAuth, OAuth2Error, OAuth2Tokens, OpenStackAuthType,
    OpenStackOAuth2Flow, RequestTarget, find_auth_plugin,
    types::{AuthResponse, Project, ServiceEndpoints, TokenInfo, TokenTimestamp},
};
use openstack_sdk_core::api::AsyncClient;
use openstack_sdk_core::auth::{
    AuthState,
    auth_helper::{AuthHelper, AuthHelperError, Noop},
    gather_auth_data,
};
use openstack_sdk_core::catalog::CatalogError;
use openstack_sdk_core::error::OpenStackError;
use openstack_sdk_core::oauth2::Renew;
use openstack_sdk_core::types::{ApiVersion, ServiceType};

use super::AsyncOpenStack;

type Plugin = &'static dyn OpenStackAuthType;

/// Tokens expiring within this time are renewed before streaming requests.
const EXPIRY_MARGIN: Duration = Duration::from_secs(30);

#[derive(Deserialize)]
struct CatalogResponse {
    catalog: Vec<ServiceEndpoints>,
}

fn error(err: OAuth2Error) -> OpenStackError {
    AuthError::plugin(err).into()
}

fn flow_of(plugin: Plugin) -> Result<&'static dyn OpenStackOAuth2Flow, OpenStackError> {
    plugin
        .oauth2()
        .ok_or_else(|| error(OAuth2Error::LoginRequired))
}

fn is_unauthorized(err: &AuthError) -> bool {
    match err {
        AuthError::Identity(data) => data.code == 401,
        AuthError::UnknownAuth { code, .. } => *code == 401,
        _ => false,
    }
}

/// The session's helper, without a way to start a login: a rejected token must
/// not make a request wait for the user.
pub(super) struct NoLogin(pub(super) Box<dyn AuthHelper>);

#[async_trait]
impl AuthHelper for NoLogin {
    fn clone_box(&self) -> Box<dyn AuthHelper> {
        Box::new(Self(self.0.clone_box()))
    }
    fn is_interactive(&self) -> bool {
        false
    }
    fn show_message(&self, message: &str) {
        self.0.show_message(message);
    }
    async fn get(&self, field: String, cloud: Option<String>) -> Result<String, AuthHelperError> {
        self.0.get(field, cloud).await
    }
    async fn get_secret(
        &self,
        field: String,
        cloud: Option<String>,
    ) -> Result<SecretString, AuthHelperError> {
        self.0.get_secret(field, cloud).await
    }
}

/// Answers with the values typed in at the login, everything else is left to
/// the session's helper.
struct Remembered {
    values: BTreeMap<String, String>,
    helper: Box<dyn AuthHelper>,
}

#[async_trait]
impl AuthHelper for Remembered {
    fn clone_box(&self) -> Box<dyn AuthHelper> {
        Box::new(Self {
            values: self.values.clone(),
            helper: self.helper.clone_box(),
        })
    }
    fn is_interactive(&self) -> bool {
        self.helper.is_interactive()
    }
    fn show_message(&self, message: &str) {
        self.helper.show_message(message);
    }
    async fn get(&self, field: String, cloud: Option<String>) -> Result<String, AuthHelperError> {
        match self.values.get(&field) {
            Some(value) => Ok(value.clone()),
            None => self.helper.get(field, cloud).await,
        }
    }
    async fn get_secret(
        &self,
        field: String,
        cloud: Option<String>,
    ) -> Result<SecretString, AuthHelperError> {
        self.helper.get_secret(field, cloud).await
    }
}

/// The request target equivalent to a token scope.
fn request_target(scope: &AuthTokenScope) -> Result<Option<RequestTarget>, OAuth2Error> {
    Ok(match scope {
        AuthTokenScope::Project(project) => Some(RequestTarget::Project(
            project
                .id
                .clone()
                .ok_or(OAuth2Error::TargetIdRequired("project_id"))?,
        )),
        AuthTokenScope::Domain(domain) => Some(RequestTarget::Domain(
            domain
                .id
                .clone()
                .ok_or(OAuth2Error::TargetIdRequired("domain_id"))?,
        )),
        AuthTokenScope::System(system) if system.all == Some(true) => Some(RequestTarget::System),
        _ => None,
    })
}

pub(super) fn target_project(bearer: &BearerAuth) -> Option<Project> {
    match &bearer.target {
        Some(RequestTarget::Project(id)) => Some(Project {
            id: Some(id.clone()),
            name: None,
            domain: None,
        }),
        _ => None,
    }
}

/// A bearer token is not scoped: only the expiration and, if the authorization
/// server tells, the user are known.
pub(super) fn bearer_info(bearer: &BearerAuth) -> Option<AuthResponse> {
    let expires_at = UNIX_EPOCH + Duration::from_secs(u64::try_from(bearer.expires_at).ok()?);
    Some(AuthResponse {
        token: TokenInfo {
            user: bearer.user.clone().unwrap_or_default(),
            expires_at: TokenTimestamp::from(expires_at),
            ..Default::default()
        },
    })
}

pub(super) fn bearer_state(bearer: &BearerAuth, offset: Option<Duration>) -> AuthState {
    let now = jiff::Timestamp::now().as_second();
    let offset = offset.map_or(0, |o| i64::try_from(o.as_secs()).unwrap_or(i64::MAX));
    if bearer.expires_at <= now {
        AuthState::Expired
    } else if bearer.expires_at <= now.saturating_add(offset) {
        AuthState::AboutToExpire
    } else {
        AuthState::Valid
    }
}

impl AsyncOpenStack {
    /// The auth plugin of the connection, if it sends OAuth2 bearer tokens.
    pub(super) fn oauth2_plugin(&self) -> Option<Plugin> {
        find_auth_plugin(self.config.auth_type.as_deref()?)
            .filter(|p| p.oauth2().is_some_and(|flow| !flow.is_federated()))
    }

    /// The auth plugin of the connection, if it federates OAuth2 tokens.
    #[cfg(feature = "identity")]
    pub(super) fn federated_plugin(&self) -> Option<Plugin> {
        find_auth_plugin(self.config.auth_type.as_deref()?)
            .filter(|p| p.oauth2().is_some_and(|flow| flow.is_federated()))
    }

    /// Settings of an OAuth2 plugin: from the configuration, from the saved
    /// login or from the user.
    pub(super) async fn oauth2_values<A>(
        &self,
        requirements: &serde_json::Value,
        helper: &A,
        renew: bool,
    ) -> Result<HashMap<String, SecretString>, OpenStackError>
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        let store = self.session_write("oauth2_values").state.token_store();
        // A renewal at the user's request lets them correct what they typed.
        let ask_again = renew && helper.is_interactive() && store.ask_again_once();
        let saved = (!ask_again).then(|| store.tokens()).flatten();
        let helper = Remembered {
            values: saved.map(|t| t.login_values).unwrap_or_default(),
            helper: helper.clone_box(),
        };
        gather_auth_data(requirements, &self.config, &helper).await
    }

    /// Get an unscoped Keystone token for the saved, refreshed or new token of
    /// the identity provider.
    pub(super) async fn federated_auth<A>(
        &self,
        flow: &'static dyn OpenStackOAuth2Flow,
        identity_url: &url::Url,
        values: &HashMap<String, SecretString>,
        helper: &A,
    ) -> Result<Auth, OpenStackError>
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        let store = self.session_write("federated_auth").state.token_store();
        let mut rejected: Option<SecretString> = None;
        loop {
            let renew = rejected.as_ref().map_or(Renew::IfExpired, Renew::Rejected);
            let tokens = store
                .acquire(flow, &self.client, identity_url, values, renew, helper)
                .await
                .map_err(error)?;
            match flow
                .exchange(&self.client, identity_url, values, &tokens.access_token)
                .await
            {
                Ok(token) => return Ok(Auth::AuthToken(Box::new(token))),
                // The provider may have revoked a token which is not expired.
                Err(err) if is_unauthorized(&err) && rejected.is_none() && !tokens.fresh_login => {
                    rejected = Some(tokens.access_token);
                }
                Err(err) => return Err(err.into()),
            }
        }
    }

    fn set_bearer(
        &self,
        tokens: OAuth2Tokens,
        target: Option<RequestTarget>,
    ) -> Result<(), OpenStackError> {
        self.set_auth(
            Auth::Bearer(Box::new(BearerAuth {
                token: tokens.access_token,
                expires_at: tokens.expires_at,
                target,
                user: tokens.user,
            })),
            true,
        )
    }

    async fn acquire_oauth2<A>(
        &self,
        plugin: Plugin,
        target: Option<RequestTarget>,
        helper: &A,
        renew: Renew<'_>,
    ) -> Result<OAuth2Tokens, OpenStackError>
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        let values = self
            .oauth2_values(
                &plugin.requirements(None)?,
                helper,
                matches!(renew, Renew::Force),
            )
            .await?;
        let identity_url = self
            .get_service_endpoint(
                &ServiceType::Identity,
                Some(&ApiVersion::from(plugin.api_version())),
            )
            .await?
            .url()
            .clone();
        let store = self.session_write("acquire_oauth2").state.token_store();
        let tokens = store
            .acquire(
                flow_of(plugin)?,
                &self.client,
                &identity_url,
                &values,
                renew,
                helper,
            )
            .await
            .map_err(error)?;
        self.set_bearer(tokens.clone(), target)?;
        Ok(tokens)
    }

    pub(super) async fn authorize_oauth2<A>(
        &self,
        plugin: Plugin,
        scope: &AuthTokenScope,
        helper: &A,
        renew_auth: bool,
    ) -> Result<(), OpenStackError>
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        let previous = {
            let session = self.session_read("authorize_oauth2: previous");
            match &session.auth {
                Auth::Bearer(bearer) => Some((bearer.target.clone(), session.catalog.clone())),
                _ => None,
            }
        };
        let res = self
            .switch_oauth2_target(plugin, scope, helper, renew_auth)
            .await;
        if res.is_err()
            && let Some((target, catalog)) = previous
        {
            // The token may have been renewed meanwhile, only the target and
            // its catalog are restored.
            let mut session = self.session_write("authorize_oauth2: restore");
            if let Auth::Bearer(bearer) = &mut session.auth {
                bearer.target = target;
                session.auth_generation = session.auth_generation.wrapping_add(1);
                session.catalog = catalog;
            }
        }
        res
    }

    async fn switch_oauth2_target<A>(
        &self,
        plugin: Plugin,
        scope: &AuthTokenScope,
        helper: &A,
        renew_auth: bool,
    ) -> Result<(), OpenStackError>
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        let target = request_target(scope).map_err(error)?;
        let renew = if renew_auth {
            Renew::Force
        } else {
            Renew::IfExpired
        };
        let tokens = self
            .acquire_oauth2(plugin, target.clone(), helper, renew)
            .await?;

        // Keystone only returns a catalog for a project.
        if let Some(RequestTarget::Project(id)) = target.clone() {
            {
                let mut session = self.session_write("authorize_oauth2: project");
                session.catalog.set_project_id(Some(id));
                session.catalog.configure(&self.config)?;
            }
            match self.read_project_catalog().await {
                // The token may be revoked although it is not expired.
                Err(OpenStackError::Catalog {
                    source: CatalogError::Http { status, .. },
                }) if status == http::StatusCode::UNAUTHORIZED && !tokens.fresh_login => {
                    let renew = Renew::Rejected(&tokens.access_token);
                    self.acquire_oauth2(plugin, target, helper, renew).await?;
                    self.read_project_catalog().await?;
                }
                res => res?,
            }
        } else {
            self.session_write("authorize_oauth2: no catalog")
                .catalog
                .forget_token_catalog();
        }
        Ok(())
    }

    /// `GET /v3/auth/catalog`. The default identity endpoint may be the v4
    /// one, which has no catalog, so v3 is requested explicitly.
    async fn read_project_catalog(&self) -> Result<(), OpenStackError> {
        let url = self
            .get_service_endpoint(&ServiceType::Identity, Some(&ApiVersion::from((3, 0))))
            .await?
            .url()
            .join("auth/catalog")
            .map_err(AuthError::from)?;
        // Not `rest_async`: a 401 is handled by the caller, which may log in.
        let auth = self.auth_snapshot.load().auth.clone();
        let rsp = self
            .rest_with_auth_async(
                http::Request::builder()
                    .method(http::Method::GET)
                    .uri(url.as_str()),
                Vec::new(),
                &auth,
            )
            .await?;
        if !rsp.status().is_success() {
            return Err(CatalogError::Http {
                status: rsp.status(),
                body: String::from_utf8_lossy(rsp.body()).into_owned(),
            }
            .into());
        }
        let catalog: CatalogResponse = serde_json::from_slice(rsp.body())?;
        self.session_write("read_project_catalog")
            .catalog
            .process_catalog_endpoints(&catalog.catalog)?;
        Ok(())
    }

    /// Replace the access token the server has rejected. The catalog is kept,
    /// fetching it here would recurse into the 401 handling.
    pub(super) async fn renew_rejected_oauth2(&self, plugin: Plugin) -> Result<(), OpenStackError> {
        let Auth::Bearer(bearer) = self.session_read("renew_rejected_oauth2").auth.clone() else {
            return Err(OpenStackError::NoAuth);
        };
        let renew = Renew::Rejected(&bearer.token);
        match self.auth_helper.clone() {
            Some(helper) => {
                let helper = NoLogin(helper.clone_box());
                self.acquire_oauth2(plugin, bearer.target.clone(), &helper, renew)
                    .await?;
            }
            None => {
                self.acquire_oauth2(plugin, bearer.target.clone(), &Noop::default(), renew)
                    .await?;
            }
        }
        Ok(())
    }

    /// Whether a 401 for this request is a reason to renew the token. Services
    /// other than Keystone reject bearer tokens, valid or not.
    pub(super) async fn may_renew_oauth2(&self, uri: &http::Uri) -> bool {
        if self.oauth2_plugin().is_none() {
            return true;
        }
        let Auth::Bearer(bearer) = self.session_read("may_renew_oauth2").auth.clone() else {
            return true;
        };
        if !matches!(bearer_state(&bearer, Some(EXPIRY_MARGIN)), AuthState::Valid) {
            return true;
        }
        let uri = uri.to_string();
        let under = |base: &url::Url| {
            // A root URL would also match the other services of that host.
            base.path() != "/"
                && uri.starts_with(&format!("{}/", base.as_str().trim_end_matches('/')))
        };
        if let Some(auth_url) = self.config.auth.as_ref().and_then(|a| a.auth_url.as_ref())
            && url::Url::parse(auth_url).is_ok_and(|url| under(&url))
        {
            return true;
        }
        for version in [3, 4] {
            let version = ApiVersion::from((version, 0));
            if let Ok(endpoint) = self
                .get_service_endpoint(&ServiceType::Identity, Some(&version))
                .await
                && under(endpoint.url())
            {
                return true;
            }
        }
        false
    }

    /// Streaming requests cannot be repeated after a 401: renew an expiring
    /// token before sending them. Failures are left for the request to report.
    pub(super) async fn renew_expiring_oauth2(&self) {
        let Some(plugin) = self.oauth2_plugin() else {
            return;
        };
        let _guard = self.reauth_lock.lock().await;
        let Auth::Bearer(bearer) = self.session_read("renew_expiring_oauth2").auth.clone() else {
            return;
        };
        if matches!(bearer_state(&bearer, Some(EXPIRY_MARGIN)), AuthState::Valid) {
            return;
        }
        if let Err(err) = self.renew_bearer(plugin, &bearer, Renew::IfExpired).await {
            warn!("Cannot renew the expiring access token: {err}");
        }
    }

    /// New access token for the same target.
    async fn renew_bearer(
        &self,
        plugin: Plugin,
        bearer: &BearerAuth,
        renew: Renew<'_>,
    ) -> Result<(), OpenStackError> {
        let target = bearer.target.clone();
        match self.auth_helper.clone() {
            Some(helper) => {
                let helper = NoLogin(helper.clone_box());
                self.acquire_oauth2(plugin, target, &helper, renew).await?;
            }
            None => {
                self.acquire_oauth2(plugin, target, &Noop::default(), renew)
                    .await?;
            }
        }
        Ok(())
    }

    /// Use the saved access token without contacting the cloud.
    pub(super) fn load_oauth2_auth(
        &self,
        scope: Option<&AuthTokenScope>,
    ) -> Result<(), OpenStackError> {
        let store = self.session_write("load_oauth2_auth").state.token_store();
        if let Some(tokens) = store.peek() {
            let target = scope.and_then(|s| request_target(s).ok().flatten());
            self.set_bearer(tokens, target)?;
        }
        Ok(())
    }

    /// Revoke the refresh token and forget the tokens. Result as of
    /// [`TokenStore::revoke`](openstack_sdk_core::oauth2::TokenStore::revoke).
    #[cfg(feature = "identity")]
    pub(super) async fn revoke_oauth2(
        &self,
        plugin: Plugin,
    ) -> Result<Option<bool>, OpenStackError> {
        // Nothing is required: what was typed in at the login is saved with
        // the tokens, and they are deleted in any case.
        let mut requirements = plugin.requirements(None)?;
        requirements["required"] = serde_json::Value::Null;
        let values = gather_auth_data(&requirements, &self.config, &Noop::default()).await?;
        let store = self.session_write("revoke_oauth2").state.token_store();
        let revoked = store.revoke(flow_of(plugin)?, &self.client, &values).await;
        self.clear_auth_cache();
        self.set_auth(Auth::None, true)?;
        revoked.map_err(error)
    }
}

#[cfg(test)]
mod tests {
    use httpmock::Method::{GET, POST};
    use httpmock::MockServer;
    use secrecy::ExposeSecret;
    use serde_json::json;

    use openstack_sdk_auth_core::{AuthTokenScope, types::Project};
    use openstack_sdk_core::api::{AsyncClient, RestClient};
    use openstack_sdk_core::config::{Auth, CloudConfig};

    use crate::AsyncOpenStack;
    use crate::types::ServiceType;
    use openstack_sdk_core::auth::auth_helper::{AuthHelper, AuthHelperError, Dialoguer};
    use secrecy::SecretString;

    fn config(server: &MockServer) -> CloudConfig {
        CloudConfig {
            auth_type: Some("v4oauth2devicecode".into()),
            auth: Some(Auth {
                auth_url: Some(server.url("/v3")),
                project_id: Some("p1".into()),
                client_id: Some("cli".into()),
                oauth2_domain_id: Some("dom".into()),
                ..Default::default()
            }),
            auth_cache: Some(false),
            ..Default::default()
        }
    }

    async fn keystone(server: &MockServer) {
        let versions = json!({"versions": {"values": [
            {"id": "v3.14", "status": "stable",
             "links": [{"rel": "self", "href": server.url("/v3/")}]},
            {"id": "v4.0", "status": "stable",
             "links": [{"rel": "self", "href": server.url("/v4/")}]},
        ]}});
        for path in ["/", "/v3", "/v3/", "/v4", "/v4/"] {
            let body = versions.clone();
            server
                .mock_async(|when, then| {
                    when.method(GET).path(path);
                    then.status(200).json_body(body);
                })
                .await;
        }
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
        server
            .mock_async(|when, then| {
                when.method(POST).path("/device");
                then.status(200).json_body(json!({
                    "device_code": "dc", "user_code": "CODE",
                    "verification_uri": "http://ks/device",
                    "expires_in": 60, "interval": 1,
                }));
            })
            .await;
        server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/token")
                    .body_includes("device_code=dc");
                then.status(200).json_body(
                    json!({"access_token": "at1", "refresh_token": "rt1", "expires_in": 900}),
                );
            })
            .await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/auth/catalog")
                    .header("authorization", "Bearer at1")
                    .header("openstack-target", "project=\"p1\"");
                then.status(200).json_body(json!({"catalog": [{
                    "id": "0", "type": "identity", "name": "keystone",
                    "endpoints": [{"id": "0", "interface": "public",
                                   "region": "R", "url": server.url("/elsewhere/v3")}],
                }, {
                    "id": "1", "type": "compute", "name": "nova",
                    "endpoints": [{"id": "2", "interface": "public",
                                   "region": "R", "url": server.url("/compute")}],
                }]}));
            })
            .await;
    }

    async fn connect(server: &MockServer) -> AsyncOpenStack {
        AsyncOpenStack::builder(&config(server))
            .auth_helper(Dialoguer::default())
            .connect()
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn connect_logs_in_and_reads_catalog_with_bearer() {
        let server = MockServer::start_async().await;
        keystone(&server).await;

        let client = connect(&server).await;

        assert_eq!(
            client.get_current_project().and_then(|p| p.id).as_deref(),
            Some("p1")
        );
        assert!(client.get_auth_state(None).is_some());
        assert_eq!(
            client
                .get_service_endpoint(&ServiceType::Compute, None)
                .await
                .unwrap()
                .url()
                .as_str()
                .trim_end_matches('/'),
            server.url("/compute")
        );
    }

    #[tokio::test]
    async fn rejected_access_token_is_refreshed_and_request_repeated() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let client = connect(&server).await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/users")
                    .header("authorization", "Bearer at1");
                then.status(401);
            })
            .await;
        let retried = server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/users")
                    .header("authorization", "Bearer at2")
                    .header("openstack-target", "project=\"p1\"");
                then.status(200);
            })
            .await;
        let refresh = server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/token")
                    .body_includes("refresh_token=rt1");
                then.status(200).json_body(
                    json!({"access_token": "at2", "refresh_token": "rt2", "expires_in": 900}),
                );
            })
            .await;

        let response = client
            .rest_async(
                http::Request::builder()
                    .method(http::Method::GET)
                    .uri(server.url("/v3/users")),
                Vec::new(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), 200);
        refresh.assert_async().await;
        retried.assert_async().await;
    }

    #[tokio::test]
    async fn logout_revokes_the_refresh_token() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let client = connect(&server).await;
        let revoke = server
            .mock_async(|when, then| {
                when.method(POST).path("/revoke").body_includes("token=rt1");
                then.status(200);
            })
            .await;

        assert!(client.revoke_current_token().await.unwrap());
        revoke.assert_async().await;
        assert!(client.get_auth_token().is_none());
    }

    #[tokio::test]
    async fn target_needs_ids() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let mut config = config(&server);
        if let Some(auth) = &mut config.auth {
            auth.project_id = None;
            auth.project_name = Some("demo".into());
        }
        let err = AsyncOpenStack::builder(&config)
            .auth_helper(Dialoguer::default())
            .connect()
            .await
            .unwrap_err();
        assert!(err.to_string().contains("project_id"), "{err}");
    }

    fn federated_config(server: &MockServer) -> CloudConfig {
        CloudConfig {
            auth_type: Some("v3oidcdeviceauthz".into()),
            auth: Some(Auth {
                auth_url: Some(server.url("/v3")),
                project_id: Some("p1".into()),
                identity_provider: Some("idp".into()),
                protocol: Some("openid".into()),
                client_id: Some("cli".into()),
                access_token_endpoint: Some(server.url("/token")),
                device_authorization_endpoint: Some(server.url("/device")),
                ..Default::default()
            }),
            auth_cache: Some(false),
            ..Default::default()
        }
    }

    fn token_body(scoped: bool) -> serde_json::Value {
        let mut token = json!({
            "expires_at": "2099-01-01T00:00:00Z",
            "methods": ["mapped"],
            "user": {"id": "u", "name": "u", "domain": {"id": "d"}},
        });
        if scoped {
            token["project"] = json!({"id": "p1", "name": "p", "domain": {"id": "d"}});
        }
        json!({"token": token})
    }

    /// Federation endpoint accepting the IdP token and the rescope.
    async fn federation(server: &MockServer) -> (httpmock::Mock<'_>, httpmock::Mock<'_>) {
        let exchange = server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/v3/OS-FEDERATION/identity_providers/idp/protocols/openid/auth")
                    .header("authorization", "Bearer at1");
                then.status(201)
                    .header("x-subject-token", "unscoped")
                    .json_body(token_body(false));
            })
            .await;
        let rescope = server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/v3/auth/tokens")
                    .body_includes("unscoped");
                then.status(201)
                    .header("x-subject-token", "scoped")
                    .json_body(token_body(true));
            })
            .await;
        (exchange, rescope)
    }

    async fn connect_federated(server: &MockServer) -> AsyncOpenStack {
        AsyncOpenStack::builder(&federated_config(server))
            .auth_helper(Dialoguer::default())
            .connect()
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn federated_login_exchanges_and_rescopes() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let (exchange, rescope) = federation(&server).await;

        let client = connect_federated(&server).await;

        exchange.assert_async().await;
        rescope.assert_async().await;
        assert_eq!(
            client
                .get_auth_token()
                .map(|t| t.expose_secret().to_string()),
            Some("scoped".to_string())
        );
    }

    #[tokio::test]
    async fn federated_401_reuses_the_idp_token_without_new_login() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let (exchange, _) = federation(&server).await;
        let client = connect_federated(&server).await;
        let rejected = server
            .mock_async(|when, then| {
                when.method(GET).path("/v3/users");
                then.status(401);
            })
            .await;
        let device = server
            .mock_async(|when, then| {
                when.method(POST).path("/device");
                then.status(500);
            })
            .await;

        let _ = client
            .rest_async(
                http::Request::builder()
                    .method(http::Method::GET)
                    .uri(server.url("/v3/users")),
                Vec::new(),
            )
            .await;

        assert!(
            rejected.calls_async().await >= 2,
            "request was not repeated"
        );
        assert_eq!(exchange.calls_async().await, 2);
        // The first device mock of `keystone` answered the login.
        assert_eq!(device.calls_async().await, 0);
    }

    #[tokio::test]
    async fn federated_logout_revokes_both_tokens() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        federation(&server).await;
        let discovery = server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/idp/.well-known/openid-configuration");
                then.status(200)
                    .json_body(json!({"revocation_endpoint": server.url("/revoke")}));
            })
            .await;
        let mut config = federated_config(&server);
        if let Some(auth) = &mut config.auth {
            auth.discovery_endpoint = Some(server.url("/idp/.well-known/openid-configuration"));
        }
        let client = AsyncOpenStack::builder(&config)
            .auth_helper(Dialoguer::default())
            .connect()
            .await
            .unwrap();
        discovery.assert_async().await;
        let keystone_revoke = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::DELETE)
                    .path("/v3/auth/tokens");
                then.status(204);
            })
            .await;
        let idp_revoke = server
            .mock_async(|when, then| {
                when.method(POST).path("/revoke").body_includes("token=rt1");
                then.status(200);
            })
            .await;

        assert!(client.revoke_current_token().await.unwrap());

        keystone_revoke.assert_async().await;
        idp_revoke.assert_async().await;
    }

    async fn catalog_of(server: &MockServer, project: &str) {
        let target = format!("project=\"{project}\"");
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/auth/catalog")
                    .header("openstack-target", target);
                then.status(200).json_body(json!({"catalog": []}));
            })
            .await;
    }

    async fn refreshed<'a>(server: &'a MockServer) -> httpmock::Mock<'a> {
        server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/token")
                    .body_includes("refresh_token=rt1");
                then.status(200).json_body(
                    json!({"access_token": "at2", "refresh_token": "rt2", "expires_in": 900}),
                );
            })
            .await
    }

    #[tokio::test]
    async fn renewal_keeps_the_switched_target() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let client = connect(&server).await;
        catalog_of(&server, "p2").await;
        let scope = AuthTokenScope::Project(Project {
            id: Some("p2".into()),
            name: None,
            domain: None,
        });
        client.authorize(Some(scope), false, false).await.unwrap();
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/users")
                    .header("authorization", "Bearer at1");
                then.status(401);
            })
            .await;
        let retried = server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/users")
                    .header("authorization", "Bearer at2")
                    .header("openstack-target", "project=\"p2\"");
                then.status(200);
            })
            .await;
        refreshed(&server).await;

        client
            .rest_async(
                http::Request::builder()
                    .method(http::Method::GET)
                    .uri(server.url("/v3/users")),
                Vec::new(),
            )
            .await
            .unwrap();

        retried.assert_async().await;
    }

    #[tokio::test]
    async fn expiring_token_is_renewed_before_a_streaming_request() {
        let server = MockServer::start_async().await;
        server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/token")
                    .body_includes("device_code=dc");
                then.status(200).json_body(
                    json!({"access_token": "at1", "refresh_token": "rt1", "expires_in": 1}),
                );
            })
            .await;
        keystone(&server).await;
        refreshed(&server).await;
        catalog_of(&server, "p1").await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/auth/catalog")
                    .header("authorization", "Bearer at1");
                then.status(200).json_body(json!({"catalog": []}));
            })
            .await;
        let download = server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/file")
                    .header("authorization", "Bearer at2");
                then.status(200);
            })
            .await;
        let client = connect(&server).await;

        client
            .download_async(
                http::Request::builder()
                    .method(http::Method::GET)
                    .uri(server.url("/file")),
                Vec::new(),
            )
            .await
            .unwrap();

        download.assert_async().await;
    }

    #[tokio::test]
    async fn non_interactive_renewal_keeps_a_valid_token() {
        let server = MockServer::start_async().await;
        server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/token")
                    .body_includes("device_code=dc");
                then.status(200)
                    .json_body(json!({"access_token": "at1", "expires_in": 900}));
            })
            .await;
        keystone(&server).await;
        let client = connect(&server).await;

        client.authorize(None, false, true).await.unwrap();
    }

    #[tokio::test]
    async fn auth_info_has_the_user_but_no_project_and_roles() {
        let server = MockServer::start_async().await;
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
                when.method(GET).path("/userinfo");
                then.status(200)
                    .json_body(json!({"sub": "u1", "preferred_username": "alice"}));
            })
            .await;
        keystone(&server).await;

        let client = connect(&server).await;

        let token = client.get_auth_info().expect("auth info").token;
        assert_eq!(token.user.id, "u1");
        assert_eq!(token.user.name, "alice");
        assert!(token.project.is_none());
        assert!(token.roles.is_none());
        assert!(token.expires_at.remaining().as_secs() > 800);
    }

    fn get(uri: String) -> http::request::Builder {
        http::Request::builder().method(http::Method::GET).uri(uri)
    }

    async fn login_returning<'a>(
        server: &'a MockServer,
        body: serde_json::Value,
    ) -> httpmock::Mock<'a> {
        server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/token")
                    .body_includes("device_code=dc");
                then.status(200).json_body(body);
            })
            .await
    }

    async fn unauthorized<'a>(server: &'a MockServer, path: &'static str) -> httpmock::Mock<'a> {
        server
            .mock_async(|when, then| {
                when.method(GET).path(path);
                then.status(401);
            })
            .await
    }

    #[tokio::test]
    async fn other_service_401_keeps_the_valid_token() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let refresh = refreshed(&server).await;
        let client = connect(&server).await;
        let nova = unauthorized(&server, "/compute/servers").await;

        let rsp = client
            .rest_async(get(server.url("/compute/servers")), Vec::new())
            .await
            .unwrap();

        assert_eq!(rsp.status(), 401);
        assert_eq!(nova.calls_async().await, 1);
        assert_eq!(refresh.calls_async().await, 0);
    }

    #[tokio::test]
    async fn other_service_401_renews_an_expiring_token() {
        let server = MockServer::start_async().await;
        login_returning(
            &server,
            json!({"access_token": "at1", "refresh_token": "rt1", "expires_in": 1}),
        )
        .await;
        keystone(&server).await;
        let refresh = refreshed(&server).await;
        catalog_of(&server, "p1").await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/auth/catalog")
                    .header("authorization", "Bearer at1");
                then.status(200).json_body(json!({"catalog": []}));
            })
            .await;
        let client = connect(&server).await;
        unauthorized(&server, "/compute/servers").await;

        let _ = client
            .rest_async(get(server.url("/compute/servers")), Vec::new())
            .await;

        assert_eq!(refresh.calls_async().await, 1);
    }

    #[tokio::test]
    async fn rejected_token_does_not_start_a_new_login() {
        let server = MockServer::start_async().await;
        login_returning(&server, json!({"access_token": "at1", "expires_in": 900})).await;
        let device = server
            .mock_async(|when, then| {
                when.method(POST).path("/device");
                then.status(200).json_body(json!({
                    "device_code": "dc", "user_code": "CODE",
                    "verification_uri": "http://ks/device",
                    "expires_in": 60, "interval": 1,
                }));
            })
            .await;
        keystone(&server).await;
        let client = connect(&server).await;
        unauthorized(&server, "/v3/users").await;

        let err = client
            .rest_async(get(server.url("/v3/users")), Vec::new())
            .await
            .unwrap_err();

        assert!(needs_login(&err), "{err:?}");
        assert_eq!(device.calls_async().await, 1);
    }

    #[tokio::test]
    async fn auth_info_is_there_without_a_known_user() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let client = connect(&server).await;

        let token = client.get_auth_info().expect("auth info").token;

        assert_eq!(token.user.id, "");
        assert!(token.expires_at.remaining().as_secs() > 800);
    }

    /// Types in the client ID, which is not configured.
    #[derive(Clone)]
    struct TypesClientId;

    #[async_trait::async_trait]
    impl AuthHelper for TypesClientId {
        fn clone_box(&self) -> Box<dyn AuthHelper> {
            Box::new(self.clone())
        }
        async fn get(&self, _: String, _: Option<String>) -> Result<String, AuthHelperError> {
            Ok("cli".into())
        }
        async fn get_secret(
            &self,
            _: String,
            _: Option<String>,
        ) -> Result<SecretString, AuthHelperError> {
            Err(AuthHelperError::NotSupported)
        }
    }

    #[tokio::test]
    async fn logout_works_with_a_typed_in_client_id() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let mut config = config(&server);
        if let Some(auth) = &mut config.auth {
            auth.client_id = None;
        }
        let client = AsyncOpenStack::builder(&config)
            .auth_helper(TypesClientId)
            .connect()
            .await
            .unwrap();
        let revoke = server
            .mock_async(|when, then| {
                when.method(POST)
                    .path("/revoke")
                    .body_includes("token=rt1")
                    .body_includes("client_id=cli");
                then.status(200);
            })
            .await;

        assert!(client.revoke_current_token().await.unwrap());
        revoke.assert_async().await;
    }

    /// Answers one question, as a user would not want to be asked twice.
    #[derive(Clone)]
    struct AnswersOnce(std::sync::Arc<std::sync::atomic::AtomicUsize>);

    #[async_trait::async_trait]
    impl AuthHelper for AnswersOnce {
        fn clone_box(&self) -> Box<dyn AuthHelper> {
            Box::new(self.clone())
        }
        async fn get(&self, _: String, _: Option<String>) -> Result<String, AuthHelperError> {
            match self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst) {
                0 => Ok("cli".into()),
                _ => Err(AuthHelperError::NotSupported),
            }
        }
        async fn get_secret(
            &self,
            _: String,
            _: Option<String>,
        ) -> Result<SecretString, AuthHelperError> {
            Err(AuthHelperError::NotSupported)
        }
    }

    #[tokio::test]
    async fn value_typed_at_login_is_not_asked_again() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let mut config = config(&server);
        if let Some(auth) = &mut config.auth {
            auth.client_id = None;
        }
        let helper = AnswersOnce(Default::default());
        let client = AsyncOpenStack::builder(&config)
            .auth_helper(helper.clone())
            .connect()
            .await
            .unwrap();

        client
            .authorize_with_auth_helper(None, &helper, false)
            .await
            .unwrap();
    }

    async fn device_logins(server: &MockServer) -> httpmock::Mock<'_> {
        server
            .mock_async(|when, then| {
                when.method(POST).path("/device");
                then.status(200).json_body(json!({
                    "device_code": "dc", "user_code": "CODE",
                    "verification_uri": "http://ks/device",
                    "expires_in": 60, "interval": 1,
                }));
            })
            .await
    }

    #[tokio::test]
    async fn streaming_request_does_not_start_a_login() {
        let server = MockServer::start_async().await;
        login_returning(&server, json!({"access_token": "at1", "expires_in": 1})).await;
        let device = device_logins(&server).await;
        keystone(&server).await;
        catalog_of(&server, "p1").await;
        server
            .mock_async(|when, then| {
                when.method(GET).path("/file");
                then.status(200);
            })
            .await;
        let client = connect(&server).await;

        let _ = client
            .download_async(get(server.url("/file")), Vec::new())
            .await;

        assert_eq!(device.calls_async().await, 1);
    }

    #[tokio::test]
    async fn federated_401_does_not_start_a_login() {
        let server = MockServer::start_async().await;
        login_returning(&server, json!({"access_token": "at1", "expires_in": 1})).await;
        let device = device_logins(&server).await;
        keystone(&server).await;
        federation(&server).await;
        let client = connect_federated(&server).await;
        unauthorized(&server, "/v3/users").await;

        let _ = client
            .rest_async(get(server.url("/v3/users")), Vec::new())
            .await;

        assert_eq!(device.calls_async().await, 1);
    }

    #[tokio::test]
    async fn rejected_fresh_federated_login_is_not_repeated() {
        let server = MockServer::start_async().await;
        // No refresh token: a second attempt would need another login.
        login_returning(&server, json!({"access_token": "at1", "expires_in": 900})).await;
        let device = device_logins(&server).await;
        keystone(&server).await;
        unauthorized_post(
            &server,
            "/v3/OS-FEDERATION/identity_providers/idp/protocols/openid/auth",
        )
        .await;

        let res = AsyncOpenStack::builder(&federated_config(&server))
            .auth_helper(Dialoguer::default())
            .connect()
            .await;

        assert!(res.is_err());
        assert_eq!(device.calls_async().await, 1);
    }

    async fn unauthorized_post<'a>(
        server: &'a MockServer,
        path: &'static str,
    ) -> httpmock::Mock<'a> {
        server
            .mock_async(|when, then| {
                when.method(POST).path(path);
                then.status(401)
                    .json_body(json!({"error": {"code": 401, "message": "no"}}));
            })
            .await
    }

    #[tokio::test]
    async fn catalog_rejecting_a_stored_token_leads_to_a_login() {
        let server = MockServer::start_async().await;
        let first =
            login_returning(&server, json!({"access_token": "old", "expires_in": 900})).await;
        let device = device_logins(&server).await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/auth/catalog")
                    .header("openstack-target", "project=\"p1\"")
                    .header("authorization", "Bearer old");
                then.status(200).json_body(json!({"catalog": []}));
            })
            .await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/auth/catalog")
                    .header("openstack-target", "project=\"p2\"")
                    .header("authorization", "Bearer old");
                then.status(401);
            })
            .await;
        keystone(&server).await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/auth/catalog")
                    .header("openstack-target", "project=\"p2\"")
                    .header("authorization", "Bearer at1");
                then.status(200).json_body(json!({"catalog": []}));
            })
            .await;
        let client = connect(&server).await;
        // The next login answers with the `at1` token of `keystone`.
        first.delete_async().await;
        let scope = AuthTokenScope::Project(Project {
            id: Some("p2".into()),
            name: None,
            domain: None,
        });

        client
            .authorize_with_auth_helper(Some(scope), &Dialoguer::default(), false)
            .await
            .unwrap();

        assert_eq!(device.calls_async().await, 2);
    }

    fn needs_login(err: &(dyn std::error::Error + 'static)) -> bool {
        std::iter::successors(Some(err), |e| e.source()).any(|e| {
            matches!(
                e.downcast_ref::<openstack_sdk_auth_core::OAuth2Error>(),
                Some(openstack_sdk_auth_core::OAuth2Error::LoginRequired)
            )
        })
    }

    fn project(id: &str) -> AuthTokenScope {
        AuthTokenScope::Project(Project {
            id: Some(id.into()),
            name: None,
            domain: None,
        })
    }

    #[tokio::test]
    async fn failed_project_switch_keeps_the_previous_target() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let client = connect(&server).await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/auth/catalog")
                    .header("openstack-target", "project=\"p2\"");
                then.status(500);
            })
            .await;
        server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/v3/users")
                    .header("openstack-target", "project=\"p1\"");
                then.status(200);
            })
            .await;

        assert!(
            client
                .authorize(Some(project("p2")), false, false)
                .await
                .is_err()
        );

        let rsp = client
            .rest_async(get(server.url("/v3/users")), Vec::new())
            .await
            .unwrap();
        assert_eq!(rsp.status(), 200);
        assert_eq!(
            client.get_current_project().and_then(|p| p.id).as_deref(),
            Some("p1")
        );
    }

    fn without_client_id(server: &MockServer) -> CloudConfig {
        let mut config = config(server);
        if let Some(auth) = &mut config.auth {
            auth.client_id = None;
        }
        config
    }

    #[tokio::test]
    async fn renewed_login_and_project_switch_ask_once() {
        let server = MockServer::start_async().await;
        login_returning(&server, json!({"access_token": "at1", "expires_in": 900})).await;
        let device = device_logins(&server).await;
        keystone(&server).await;
        catalog_of(&server, "p2").await;
        let helper = AnswersOnce(Default::default());
        let client = AsyncOpenStack::builder(&without_client_id(&server))
            .auth_helper(helper.clone())
            .renew_auth(true)
            .connect()
            .await
            .unwrap();

        client
            .authorize_with_auth_helper(Some(project("p2")), &helper, true)
            .await
            .unwrap();

        assert_eq!(device.calls_async().await, 1);
    }

    #[tokio::test]
    async fn renewal_asks_for_typed_values_again() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let helper = AnswersOnce(Default::default());
        let client = AsyncOpenStack::builder(&without_client_id(&server))
            .auth_helper(helper.clone())
            .connect()
            .await
            .unwrap();
        let again = AnswersOnce(Default::default());
        refreshed(&server).await;
        catalog_of(&server, "p1").await;

        client
            .authorize_with_auth_helper(None, &again, true)
            .await
            .unwrap();

        assert_eq!(again.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn forced_renewal_without_a_terminal_uses_the_refresh_token() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let refresh = refreshed(&server).await;
        let client = connect(&server).await;
        catalog_of(&server, "p1").await;

        client.authorize(None, false, true).await.unwrap();

        assert_eq!(refresh.calls_async().await, 1);
    }

    #[tokio::test]
    async fn domain_switch_drops_the_project_catalog() {
        let server = MockServer::start_async().await;
        keystone(&server).await;
        let client = connect(&server).await;
        let scope = AuthTokenScope::Domain(openstack_sdk_auth_core::types::Domain {
            id: Some("d1".into()),
            name: None,
        });

        client.authorize(Some(scope), false, false).await.unwrap();

        assert!(
            client
                .get_service_endpoint(&ServiceType::Compute, None)
                .await
                .is_err()
        );
        assert!(
            client
                .get_service_endpoint(&ServiceType::Identity, None)
                .await
                .is_ok()
        );
    }
}
