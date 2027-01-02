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

//! Asynchronous OpenStack client

use std::collections::HashMap;
use std::convert::TryInto;
use std::fmt::{self, Debug};
use std::ops::{Deref, DerefMut};
use std::str::FromStr;
use std::sync::{Arc, Weak};
use std::time::{Duration, SystemTime};
use std::{fs, path::PathBuf};

use arc_swap::ArcSwap;
use async_trait::async_trait;
use bytes::Bytes;
use futures::io::{Error as IoError, ErrorKind as IoErrorKind};
use futures::stream::TryStreamExt;
use http::{HeaderMap, HeaderName, HeaderValue, Response as HttpResponse, StatusCode, header};
use parking_lot::RwLock;
use reqwest::{Certificate, Request, Response};
use secrecy::{ExposeSecret, SecretString};
use tokio_util::codec;
use tokio_util::compat::FuturesAsyncReadCompatExt;
use tracing::{Level, debug, enabled, error, event, info, instrument, trace, warn};

use openstack_sdk_auth_core::{
    Auth, AuthError, AuthToken, OpenStackAuthType,
    authtoken::AuthTokenError,
    authtoken_scope::AuthTokenScope,
    find_auth_plugin,
    types::{AuthResponse, Project, ServiceEndpoints},
};

// Private use of auth plugins for token refresh and receipt handling.
use openstack_sdk_auth_receipt as token_receipt;
use openstack_sdk_auth_token as token_auth;

use crate::auth::authtoken::{AuthType, build_token_info_endpoint};
use crate::session;

use openstack_sdk_core::api::{self, AsyncClient, MicroVersionStrategy, QueryAsync, query, raw};
use openstack_sdk_core::auth::{
    AuthState,
    auth_helper::{AuthHelper, Dialoguer, Noop},
    gather_auth_data,
};
use openstack_sdk_core::catalog::{Catalog, CatalogError, ServiceEndpoint};
use openstack_sdk_core::config::CloudConfig;
use openstack_sdk_core::error::{OpenStackError, OpenStackResult, RestError};
use openstack_sdk_core::session::AuthSnapshot;
use openstack_sdk_core::types::{ApiVersion, BoxedAsyncRead, ServiceType};
use openstack_sdk_core::utils::expand_tilde;

mod oauth2;

/// Asynchronous client for the OpenStack API for a single user
///
/// Separate Identity (not the scope) should use separate instances of this.
/// ```rust
/// use openstack_sdk::api::{paged, Pagination, QueryAsync};
/// use openstack_sdk::{AsyncOpenStack, config::ConfigFile, OpenStackError};
/// use openstack_sdk::types::ServiceType;
/// use openstack_sdk::api::compute::v2::flavor::list_20;
///
/// async fn list_flavors() -> Result<(), OpenStackError> {
///     // Get the builder for the listing Flavors Endpoint
///     let mut ep_builder = list_20::Request::builder();
///     // Set the `min_disk` query param
///     ep_builder.min_disk("15");
///     let ep = ep_builder.build().unwrap();
///
///     let cfg = ConfigFile::new().unwrap();
///     // Get connection config from clouds.yaml/secure.yaml
///     let profile = cfg.get_cloud_config("devstack").unwrap().unwrap();
///     // Establish connection
///     let mut session = AsyncOpenStack::new(&profile).await?;
///
///     // Invoke service discovery when desired.
///     session.discover_service_endpoint(&ServiceType::Compute).await?;
///
///     // Execute the call with pagination limiting maximum amount of entries to 1000
///     let data: Vec<serde_json::Value> = paged(ep, Pagination::Limit(1000))
///         .query_async(&session)
///         .await.unwrap();
///
///     println!("Data = {:?}", data);
///     Ok(())
/// }
/// ```
///
/// Use [`AsyncOpenStack::builder`] instead of [`AsyncOpenStack::new`] when
/// connection-time options are needed, e.g. disabling the on-disk auth
/// cache:
/// ```rust
/// use openstack_sdk::{AsyncOpenStack, config::ConfigFile, OpenStackError};
///
/// async fn connect_without_cache() -> Result<(), OpenStackError> {
///     let cfg = ConfigFile::new().unwrap();
///     let profile = cfg.get_cloud_config("devstack").unwrap().unwrap();
///
///     let session = AsyncOpenStack::builder(&profile)
///         .disable_auth_cache(true)
///         .connect()
///         .await?;
///
///     println!("{:?}", session.get_auth_token());
///     Ok(())
/// }
/// ```
/// Default value for `max_auth_retries` when not overridden via
/// [`AsyncOpenStackBuilder::max_auth_retries`]/[`AsyncOpenStack::set_max_auth_retries`].
const DEFAULT_MAX_AUTH_RETRIES: u32 = 1;

pub struct AsyncOpenStack {
    /// The client to use for API calls.
    client: reqwest::Client,
    /// Cloud configuration
    config: CloudConfig,
    /// Session context (auth, catalog, state)
    session: Arc<RwLock<session::SessionContext>>,
    /// Lock-free snapshot of auth/catalog/region for the per-request hot
    /// path, republished by `SessionWriteGuard::drop` on every session write.
    auth_snapshot: Arc<ArcSwap<AuthSnapshot>>,
    /// Auth helper for re-authentication on 401.
    auth_helper: Option<Arc<dyn AuthHelper>>,
    /// Max retries on 401.
    max_auth_retries: u32,
    /// Single-flight guard for re-authentication, shared across all clones.
    /// Held for the duration of `handle_401_retry` so concurrent 401s queue
    /// on one re-auth instead of each running their own. Also intended to be
    /// shared with any future proactive token-renewal task.
    reauth_lock: Arc<tokio::sync::Mutex<()>>,
    /// Strategy for picking the microversion sent in the request header.
    microversion_strategy: MicroVersionStrategy,
}

impl Clone for AsyncOpenStack {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            config: self.config.clone(),
            session: Arc::clone(&self.session),
            auth_snapshot: Arc::clone(&self.auth_snapshot),
            auth_helper: self.auth_helper.clone(),
            max_auth_retries: self.max_auth_retries,
            reauth_lock: Arc::clone(&self.reauth_lock),
            microversion_strategy: self.microversion_strategy,
        }
    }
}

impl Debug for AsyncOpenStack {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("OpenStack")
            .field("service_endpoints", &self.auth_snapshot.load().catalog)
            .finish()
    }
}

#[async_trait]
impl api::RestClient for AsyncOpenStack {
    type Error = RestError;

    fn get_current_project(&self) -> Option<Project> {
        let session = self.session.read();
        match &session.auth {
            Auth::AuthToken(token) => token.auth_info.clone().and_then(|x| x.token.project),
            Auth::Bearer(bearer) => oauth2::target_project(bearer),
            _ => None,
        }
    }

    fn microversion_strategy(&self) -> MicroVersionStrategy {
        self.microversion_strategy
    }
}

fn needs_login(err: &(dyn std::error::Error + 'static)) -> bool {
    std::iter::successors(Some(err), |e| e.source()).any(|e| {
        matches!(
            e.downcast_ref::<openstack_sdk_auth_core::OAuth2Error>(),
            Some(openstack_sdk_auth_core::OAuth2Error::LoginRequired)
        )
    })
}

#[async_trait]
impl api::AsyncClient for AsyncOpenStack {
    async fn rest_async(
        &self,
        request: http::request::Builder,
        body: Vec<u8>,
    ) -> Result<HttpResponse<Bytes>, api::ApiError<<Self as api::RestClient>::Error>> {
        let (mut auth, mut generation) = {
            let snap = self.auth_snapshot.load();
            (snap.auth.clone(), snap.auth_generation)
        };
        let mut retries = 0;

        let orig_method = request.method_ref().cloned().unwrap_or(http::Method::GET);
        let orig_uri = request.uri_ref().cloned().unwrap_or_default();
        let orig_headers = request.headers_ref().cloned().unwrap_or_default();

        let mut request = Some(request);
        loop {
            let current_request = match request.take() {
                Some(r) => r,
                None => unreachable!("request missing after retry setup"),
            };
            let result = self
                .rest_with_auth_async(current_request, body.clone(), &auth)
                .await;
            let is_401 = match &result {
                Ok(rsp) => rsp.status() == http::StatusCode::UNAUTHORIZED,
                Err(_) => false,
            };
            if is_401 && retries < self.max_auth_retries && self.may_renew_oauth2(&orig_uri).await {
                warn!(
                    "Received 401 Unauthorized, retry {} of {}",
                    retries + 1,
                    self.max_auth_retries
                );
                match self.handle_401_retry(generation).await {
                    Ok(_) => {
                        (auth, generation) = {
                            let snap = self.auth_snapshot.load();
                            (snap.auth.clone(), snap.auth_generation)
                        };
                        retries += 1;
                        let mut new_builder = http::Request::builder()
                            .method(orig_method.clone())
                            .uri(orig_uri.clone());
                        for (name, value) in &orig_headers {
                            new_builder = new_builder.header(name.clone(), value.clone());
                        }
                        request = Some(new_builder);
                        continue;
                    }
                    Err(e) => {
                        warn!("401 retry failed: {}", e);
                        // Tell the user how to get out of the 401.
                        return match e {
                            OpenStackError::AuthError { source } if needs_login(&source) => {
                                Err(api::ApiError::client(RestError::AuthError { source }))
                            }
                            _ => result,
                        };
                    }
                }
            }
            return result;
        }
    }

    async fn rest_read_body_async(
        &self,
        request: http::request::Builder,
        body: BoxedAsyncRead,
    ) -> Result<HttpResponse<Bytes>, api::ApiError<<Self as api::RestClient>::Error>> {
        self.renew_expiring_oauth2().await;
        let auth = self.auth_snapshot.load().auth.clone();
        self.rest_with_auth_read_body_async(request, body, &auth)
            .await
    }

    async fn download_async(
        &self,
        request: http::request::Builder,
        body: Vec<u8>,
    ) -> Result<(HeaderMap, BoxedAsyncRead), api::ApiError<<Self as api::RestClient>::Error>> {
        self.renew_expiring_oauth2().await;
        let auth = self.auth_snapshot.load().auth.clone();
        self.download_with_auth_async(request, body, &auth).await
    }

    async fn get_service_endpoint(
        &self,
        service_type: &ServiceType,
        version: Option<&ApiVersion>,
    ) -> Result<ServiceEndpoint, api::ApiError<Self::Error>> {
        let lookup = || {
            let snap = self.auth_snapshot.load();
            let region = snap
                .region_name
                .as_ref()
                .or(self.config.region_name.as_ref());
            snap.catalog
                .get_service_endpoint(
                    service_type.to_string(),
                    version,
                    region,
                    self.config.interface.as_ref(),
                )
                .cloned()
                .map_err(api::ApiError::catalog)
        };

        let ep = match lookup() {
            Ok(ep) => return Ok(ep),
            Err(api::ApiError::Catalog {
                source: source @ CatalogError::VersionUnsupported { .. },
            }) => {
                if let CatalogError::VersionUnsupported { ver } = &source
                    && self.discover_version_at_parent(service_type, ver).await
                {
                    lookup()?
                } else {
                    return Err(api::ApiError::Catalog { source });
                }
            }
            Err(api::ApiError::Catalog { source }) => {
                if matches!(source, CatalogError::ServiceNotConfigured { .. }) {
                    info!(
                        "Service '{}' not in catalog, attempting refresh via auth/catalog",
                        service_type
                    );
                    if let Err(e) = self.refresh_catalog().await {
                        warn!("Catalog refresh failed: {}", e);
                    }
                    match lookup() {
                        Ok(ep) => {
                            debug!("Service '{}' found after catalog refresh", service_type);
                            self.persist_catalog_to_cache();
                            ep
                        }
                        Err(e) => return Err(e),
                    }
                } else {
                    return Err(api::ApiError::Catalog { source });
                }
            }
            Err(e) => return Err(e),
        };

        Ok(ep)
    }
}

/// Write guard for `SessionContext` that republishes `AuthSnapshot` on drop,
/// while the write lock is still held (the manual `Drop::drop` below runs
/// before the `guard` field's own destructor, so the store happens with the
/// lock still taken). This guarantees a concurrent hot-path reader never
/// sees a released lock with a stale snapshot: every write path that
/// mutates `auth`, `auth_generation`, `catalog`, or `region_name` is
/// automatically reflected, with no per-call-site bookkeeping required.
///
/// Trade-off: writes that only touch `state` (auth-cache bookkeeping, e.g.
/// `get_scope_auth`/`clear_all_auth`) still pay a full `AuthSnapshot`
/// rebuild — including a `Catalog` clone — since the guard can't tell which
/// fields changed. These are auth-flow writes, not per-request, so the cost
/// is bounded; revisit if `Catalog` grows large enough to matter.
struct SessionWriteGuard<'a> {
    guard: parking_lot::RwLockWriteGuard<'a, session::SessionContext>,
    snapshot: &'a ArcSwap<AuthSnapshot>,
}

impl Deref for SessionWriteGuard<'_> {
    type Target = session::SessionContext;
    fn deref(&self) -> &Self::Target {
        &self.guard
    }
}

impl DerefMut for SessionWriteGuard<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.guard
    }
}

impl Drop for SessionWriteGuard<'_> {
    fn drop(&mut self) {
        self.snapshot
            .store(Arc::new(AuthSnapshot::from(&*self.guard)));
    }
}

/// Handle to a background token-renewal task started by
/// [`AsyncOpenStack::enable_auto_renew`]. Dropping it stops the task; the
/// task also stops on its own once every `AsyncOpenStack` sharing the
/// session it was spawned for has been dropped.
pub struct RenewHandle(tokio::task::JoinHandle<()>);

impl Drop for RenewHandle {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Overrides for the underlying `reqwest::ClientBuilder`. `None` fields keep
/// [`AsyncOpenStack::new_impl_with_options`]'s existing defaults.
#[derive(Default, Clone)]
struct HttpClientOptions {
    timeout: Option<Duration>,
    connect_timeout: Option<Duration>,
    tcp_keepalive: Option<Duration>,
    gzip: Option<bool>,
    deflate: Option<bool>,
    pool_max_idle_per_host: Option<usize>,
    pool_idle_timeout: Option<Duration>,
}

/// Builder for connection-time options on [`AsyncOpenStack`], obtained via
/// [`AsyncOpenStack::builder`].
pub struct AsyncOpenStackBuilder {
    config: CloudConfig,
    disable_auth_cache: bool,
    auth_helper: Option<Arc<dyn AuthHelper>>,
    renew_auth: bool,
    max_auth_retries: u32,
    http_options: HttpClientOptions,
    microversion_strategy: MicroVersionStrategy,
}

impl AsyncOpenStackBuilder {
    fn new(config: &CloudConfig) -> Self {
        Self {
            config: config.clone(),
            disable_auth_cache: false,
            auth_helper: None,
            renew_auth: false,
            max_auth_retries: DEFAULT_MAX_AUTH_RETRIES,
            http_options: HttpClientOptions::default(),
            microversion_strategy: MicroVersionStrategy::default(),
        }
    }

    /// Disable authentication caching for the session being built. Unlike
    /// calling [`AsyncOpenStack::disable_auth_cache`] after connecting, this
    /// takes effect *before* the session reads any pre-existing on-disk
    /// cached token.
    pub fn disable_auth_cache(mut self, disable: bool) -> Self {
        self.disable_auth_cache = disable;
        self
    }

    /// Set the auth helper used for the initial authorization and for later
    /// 401 re-authentication.
    pub fn auth_helper<A>(mut self, auth_helper: A) -> Self
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        self.auth_helper = Some(Arc::new(auth_helper));
        self
    }

    /// Force renewal of authorization even if a cached token is available.
    pub fn renew_auth(mut self, renew_auth: bool) -> Self {
        self.renew_auth = renew_auth;
        self
    }

    /// Set the maximum number of retries on 401 responses.
    pub fn max_auth_retries(mut self, n: u32) -> Self {
        self.max_auth_retries = n;
        self
    }

    /// Override the request timeout (default: `CloudConfig.options.api_timeout`, or 30s).
    pub fn http_timeout(mut self, timeout: Duration) -> Self {
        self.http_options.timeout = Some(timeout);
        self
    }

    /// Override the connect timeout (default: 5s).
    pub fn http_connect_timeout(mut self, timeout: Duration) -> Self {
        self.http_options.connect_timeout = Some(timeout);
        self
    }

    /// Override the TCP keepalive interval (default: 60s).
    pub fn http_tcp_keepalive(mut self, interval: Duration) -> Self {
        self.http_options.tcp_keepalive = Some(interval);
        self
    }

    /// Enable/disable gzip response decompression (default: enabled).
    pub fn http_gzip(mut self, enable: bool) -> Self {
        self.http_options.gzip = Some(enable);
        self
    }

    /// Enable/disable deflate response decompression (default: enabled).
    pub fn http_deflate(mut self, enable: bool) -> Self {
        self.http_options.deflate = Some(enable);
        self
    }

    /// Override the maximum idle connections per host (default: 10).
    pub fn http_pool_max_idle_per_host(mut self, max: usize) -> Self {
        self.http_options.pool_max_idle_per_host = Some(max);
        self
    }

    /// Override the idle connection pool timeout (default: 30s).
    pub fn http_pool_idle_timeout(mut self, timeout: Duration) -> Self {
        self.http_options.pool_idle_timeout = Some(timeout);
        self
    }

    /// Set the microversion negotiation strategy (default: `Floor`).
    ///
    /// [`MicroVersionStrategy::Floor`] sends the lowest compatible
    /// microversion (backwards-compatible). [`MicroVersionStrategy::Ceiling`]
    /// sends the highest compatible microversion.
    pub fn microversion_strategy(mut self, strategy: MicroVersionStrategy) -> Self {
        self.microversion_strategy = strategy;
        self
    }

    /// Establish the session: resolves the Identity endpoint via version
    /// discovery, then authorizes using the configured auth helper (or
    /// [`Noop`] if none was set).
    pub async fn connect(self) -> OpenStackResult<AsyncOpenStack> {
        let cache_override = self.disable_auth_cache.then_some(false);
        let mut session = AsyncOpenStack::new_impl_with_options(
            &self.config,
            Auth::None,
            cache_override,
            &self.http_options,
        )?;
        session.max_auth_retries = self.max_auth_retries;
        session.microversion_strategy = self.microversion_strategy;

        session
            .discover_service_endpoint(&ServiceType::Identity)
            .await?;

        if let Some(auth_helper) = &self.auth_helper {
            session
                .authorize_with_auth_helper(None, auth_helper, self.renew_auth)
                .await?;
            session.auth_helper = Some(Arc::clone(auth_helper));
        } else {
            session.authorize(None, false, self.renew_auth).await?;
        }

        if self.disable_auth_cache {
            session.disable_auth_cache();
        }

        Ok(session)
    }
}

/// Load the CA certificate(s) referenced by the `cacert` configuration option.
///
/// A `cacert` file may contain either a PEM bundle (one or more
/// certificates) or a single DER-encoded certificate, mirroring the behaviour
/// of OpenSSL-based clients (such as the Python OpenStack client), which
/// accept both encodings.
///
/// When no certificate can be parsed the file is deliberately *not* silently
/// ignored: doing so would let the connection proceed without the custom CA
/// and surface much later as a confusing TLS `UnknownIssuer` error. A
/// [`OpenStackError::CacertNoCertificate`] is returned instead.
///
/// Note: even a successfully loaded CA is still verified by `rustls`/webpki,
/// which is stricter than OpenSSL. A CA that OpenSSL accepts — e.g. a
/// self-signed certificate used as its own trust anchor without `CA:TRUE`, or
/// one signed with SHA-1 — may still fail at connection time with
/// `UnknownIssuer`.
fn load_cacert(path: &str) -> OpenStackResult<Vec<Certificate>> {
    let expanded = expand_tilde(path).unwrap_or_else(|| PathBuf::from(path));
    let buf = fs::read(&expanded).map_err(|e| OpenStackError::IOWithPath {
        source: e,
        path: path.to_string(),
    })?;

    // Prefer a PEM bundle, which may hold several certificates.
    let pem_err = match Certificate::from_pem_bundle(&buf) {
        Ok(certs) if !certs.is_empty() => return Ok(certs),
        Ok(_) => None,
        Err(e) => Some(e),
    };

    // Fall back to a single DER-encoded certificate (accepted by
    // OpenSSL-based clients such as the Python OpenStack client).
    // `Certificate::from_der` does not validate the encoding, so do a cheap
    // structural check first: the file must be exactly one DER SEQUENCE.
    if is_single_der_sequence(&buf)
        && let Ok(cert) = Certificate::from_der(&buf)
    {
        return Ok(vec![cert]);
    }

    // Keep the real parser error when the file is evidently PEM.
    if let Some(e) = pem_err
        && buf.windows(10).any(|w| w == b"-----BEGIN")
    {
        return Err(OpenStackError::CacertInvalidPem {
            path: path.to_string(),
            reason: e.to_string(),
        });
    }

    Err(OpenStackError::CacertNoCertificate {
        path: path.to_string(),
    })
}

/// Check that `buf` is exactly one DER `SEQUENCE` (tag `0x30`) whose declared
/// length covers the whole buffer, i.e. no trailing bytes and no concatenated
/// certificates.
fn is_single_der_sequence(buf: &[u8]) -> bool {
    let [0x30, first, rest @ ..] = buf else {
        return false;
    };
    let (len, header) = if *first < 0x80 {
        (usize::from(*first), 2)
    } else {
        let n = usize::from(*first & 0x7f);
        if n == 0 || n > std::mem::size_of::<usize>() || rest.len() < n {
            return false;
        }
        let len = rest[..n]
            .iter()
            .fold(0usize, |acc, b| (acc << 8) | usize::from(*b));
        (len, 2 + n)
    };
    len > 0 && header.checked_add(len) == Some(buf.len())
}

impl AsyncOpenStack {
    /// Lock the session for reading. `location` is kept as a parameter for
    /// call-site self-documentation (parking_lot never poisons, so it no
    /// longer feeds an error message).
    #[allow(unused_variables)]
    fn session_read(
        &self,
        location: &'static str,
    ) -> parking_lot::RwLockReadGuard<'_, session::SessionContext> {
        self.session.read()
    }

    /// Lock the session for writing. Returns a guard that republishes
    /// `AuthSnapshot` on drop — see `SessionWriteGuard`.
    #[allow(unused_variables)]
    fn session_write(&self, location: &'static str) -> SessionWriteGuard<'_> {
        SessionWriteGuard {
            guard: self.session.write(),
            snapshot: &self.auth_snapshot,
        }
    }

    /// Basic constructor — visible to the sync facade.
    pub fn new_impl(config: &CloudConfig, auth: Auth) -> OpenStackResult<Self> {
        Self::new_impl_with_options(config, auth, None, &HttpClientOptions::default())
    }

    /// Basic constructor with an explicit auth-cache override and HTTP
    /// client overrides. `auth_cache_override` bypasses
    /// `CloudConfig.auth_cache`/global config resolution when `Some`. Used by
    /// [`AsyncOpenStackBuilder::connect`] so `disable_auth_cache()` can take
    /// effect *before* `SessionContext::new` reads any pre-existing on-disk
    /// cached token, rather than only stopping future writes, and so the
    /// `reqwest::ClientBuilder` overrides below take effect at construction.
    fn new_impl_with_options(
        config: &CloudConfig,
        auth: Auth,
        auth_cache_override: Option<bool>,
        http_options: &HttpClientOptions,
    ) -> OpenStackResult<Self> {
        // Ensure auth plugin registries are populated even if the linker
        // would otherwise strip crates with no other references.
        openstack_sdk_auth_core::anchor_plugins();
        #[cfg(feature = "wasm_plugins")]
        if let Err(e) = openstack_sdk_plugin_wasm::registry::ensure_loaded() {
            warn!("Failed to load wasm auth plugins: {e}");
        }

        let mut client_builder = reqwest::Client::builder();

        if let Some(cacert) = &config.cacert {
            if config.verify == Some(false) {
                // CA is irrelevant without verification; do not fail on a
                // stale or broken file.
                match load_cacert(cacert) {
                    Ok(certs) => {
                        for cert in certs {
                            client_builder = client_builder.add_root_certificate(cert);
                        }
                    }
                    Err(e) => warn!("Ignoring unusable `cacert` since verify is disabled: {e}"),
                }
            } else {
                for cert in load_cacert(cacert)? {
                    client_builder = client_builder.add_root_certificate(cert);
                }
            }
        }
        if let Some(false) = &config.verify {
            warn!(
                "SSL Verification is disabled! Please consider using `cacert` for adding custom certificate instead."
            );
            client_builder = client_builder.danger_accept_invalid_certs(true);
        }
        client_builder = client_builder
            .pool_max_idle_per_host(http_options.pool_max_idle_per_host.unwrap_or(10));
        client_builder = client_builder.pool_idle_timeout(
            http_options
                .pool_idle_timeout
                .unwrap_or(Duration::from_secs(30)),
        );
        client_builder = client_builder.timeout(http_options.timeout.unwrap_or_else(|| {
            Duration::from_secs(
                config
                    .options
                    .get("api_timeout")
                    .and_then(|val| val.clone().into_uint().ok())
                    .unwrap_or(30),
            )
        }));
        client_builder = client_builder.connect_timeout(
            http_options
                .connect_timeout
                .unwrap_or(Duration::from_secs(5)),
        );
        client_builder = client_builder.tcp_keepalive(
            http_options
                .tcp_keepalive
                .unwrap_or(Duration::from_secs(60)),
        );
        client_builder = client_builder.gzip(http_options.gzip.unwrap_or(true));
        client_builder = client_builder.deflate(http_options.deflate.unwrap_or(true));

        // Pass the explicit override (if any) or fall back to CloudConfig.auth_cache;
        // SessionContext resolves the remaining priority chain.
        let session_ctx =
            session::SessionContext::new(config, auth, auth_cache_override.or(config.auth_cache))?;
        let auth_snapshot = Arc::new(ArcSwap::new(Arc::new(AuthSnapshot::from(&session_ctx))));

        Ok(AsyncOpenStack {
            client: client_builder.build()?,
            config: config.clone(),
            session: Arc::new(RwLock::new(session_ctx)),
            auth_snapshot,
            auth_helper: None,
            max_auth_retries: DEFAULT_MAX_AUTH_RETRIES,
            reauth_lock: Arc::new(tokio::sync::Mutex::new(())),
            microversion_strategy: MicroVersionStrategy::default(),
        })
    }

    /// Create a new OpenStack API session from CloudConfig
    #[instrument(name = "connect", level = "trace", skip(config))]
    pub async fn new(config: &CloudConfig) -> OpenStackResult<Self> {
        Self::builder(config).connect().await
    }

    /// Create a new OpenStack API session from CloudConfig
    #[instrument(name = "connect", level = "trace", skip(config, auth_helper))]
    pub async fn new_with_authentication_helper<A>(
        config: &CloudConfig,
        auth_helper: A,
        renew_auth: bool,
    ) -> OpenStackResult<Self>
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        Self::builder(config)
            .auth_helper(auth_helper)
            .renew_auth(renew_auth)
            .connect()
            .await
    }

    /// Start building a session with connection options (auth cache, auth
    /// helper, retries, ...) beyond what the plain constructors expose. See
    /// [`AsyncOpenStackBuilder`].
    pub fn builder(config: &CloudConfig) -> AsyncOpenStackBuilder {
        AsyncOpenStackBuilder::new(config)
    }

    /// Create a new OpenStack API session from `CloudConfig`, loading any
    /// already-cached authorization but never performing network I/O to
    /// discover endpoints or obtain a fresh token.
    ///
    /// Intended for commands that only need to *report* on locally known
    /// auth state (e.g. `osc auth status`) and must keep working even when
    /// the cloud is unreachable or the cached token has expired.
    #[instrument(name = "connect_cache_only", level = "trace", skip(config))]
    pub fn new_cache_only(config: &CloudConfig) -> OpenStackResult<Self> {
        let session = Self::new_impl(config, Auth::None)?;

        let requested_scope = AuthTokenScope::try_from(&session.config).ok();
        let cached = {
            let mut inner = session.session_write("new_cache_only: get cache auth");
            match &requested_scope {
                Some(scope) => inner.state.get_scope_auth(scope),
                None => inner.state.get_any_valid_auth(),
            }
        };
        if session.oauth2_plugin().is_some() {
            session.load_oauth2_auth(requested_scope.as_ref())?;
        } else if let Some(auth) = cached {
            session.set_auth(Auth::AuthToken(Box::new(auth)), true)?;
        }

        Ok(session)
    }
    #[instrument(name = "connect", level = "trace", skip(config))]
    #[deprecated(
        since = "0.22.0",
        note = "please use `new_with_authentication_helper` instead"
    )]
    pub async fn new_interactive(config: &CloudConfig, renew_auth: bool) -> OpenStackResult<Self> {
        Self::new_with_authentication_helper(config, Dialoguer::default(), renew_auth).await
    }

    /// Set the authorization to be used by the client
    fn set_auth(&self, auth: Auth, skip_cache_update: bool) -> Result<(), OpenStackError> {
        let mut session = self.session_write("set_auth");
        session.auth = auth;
        session.auth_generation = session.auth_generation.wrapping_add(1);
        if !skip_cache_update && let Auth::AuthToken(a) = &session.auth {
            let a_clone = a.clone();
            let scope = match &a_clone.auth_info {
                Some(info) => {
                    if info.token.application_credential.is_some() {
                        AuthTokenScope::Unscoped
                    } else {
                        a_clone.get_scope()
                    }
                }
                _ => a_clone.get_scope(),
            };
            session.state.set_scope_auth(&scope, &a_clone);
        }
        Ok(())
    }

    /// Authorize against the cloud using provided credentials and get the session token.
    pub async fn authorize(
        &self,
        scope: Option<AuthTokenScope>,
        interactive: bool,
        renew_auth: bool,
    ) -> Result<(), OpenStackError> {
        if interactive {
            self.authorize_with_auth_helper(scope, &Dialoguer::default(), renew_auth)
                .await
        } else {
            self.authorize_with_auth_helper(scope, &Noop::default(), renew_auth)
                .await
        }
    }

    /// Re-authenticate with the existing auth for the given scope.
    async fn reauth(
        &self,
        auth: &AuthToken,
        scope: &AuthTokenScope,
    ) -> Result<Auth, OpenStackError> {
        Ok(token_auth::PLUGIN
            .auth(
                &self.client,
                self.get_service_endpoint(&ServiceType::Identity, Some(&ApiVersion::from((3, 0))))
                    .await?
                    .url(),
                &HashMap::from([("token".into(), auth.token.clone())]),
                Some(scope),
                None,
            )
            .await?)
    }

    /// Handle 401 Unauthorized by re-authenticating.
    ///
    /// `seen_generation` is the `auth_generation` observed by the caller
    /// before it hit the 401. Re-auth is single-flighted via `reauth_lock`:
    /// if another concurrent caller already completed a re-auth while this
    /// one was waiting for the lock, `auth_generation` will have moved on
    /// and this call skips its own re-auth.
    async fn handle_401_retry(&self, seen_generation: u64) -> Result<(), OpenStackError> {
        let _guard = self.reauth_lock.lock().await;

        let current_generation = self.auth_snapshot.load().auth_generation;
        if current_generation != seen_generation {
            // Another task already re-authed while we waited for the lock.
            return Ok(());
        }

        if let Some(plugin) = self.oauth2_plugin() {
            return self.renew_rejected_oauth2(plugin).await;
        }
        let scope = AuthTokenScope::try_from(&self.config)?;
        // Re-authenticate with current config. First try to reauth with existing token,
        // fall back to full authentication if auth_helper is available.
        let auth_helper_opt = self.auth_helper.clone();
        if let Some(auth_helper) = auth_helper_opt {
            {
                let mut session = self.session_write("handle_401_retry: clear state");
                session.state.clear_all_auth();
            }
            // A request must not wait for the user to log in at the provider.
            #[cfg(feature = "identity")]
            if self.federated_plugin().is_some() {
                let helper = oauth2::NoLogin(auth_helper.clone_box());
                return self
                    .authorize_with_auth_helper(Some(scope), &helper, true)
                    .await;
            }
            self.authorize_with_auth_helper(Some(scope), &auth_helper, true)
                .await?;
        } else {
            // No auth helper available - try to reauth with the current token
            if let Auth::AuthToken(token) = {
                let session = self.session_read("handle_401_retry: read auth");
                session.auth.clone()
            } && let Ok(new_auth) = self.reauth(&token, &scope).await
            {
                self.set_auth(new_auth, false)?;
                return Ok(());
            }
            // Reauth failed, clear state and try full auth as fallback
            {
                let mut session = self.session_write("handle_401_retry: clear state fallback");
                session.state.clear_all_auth();
            }
            self.authorize_with_auth_helper(Some(scope), &Noop::default(), true)
                .await?;
        }
        Ok(())
    }

    /// Disable authentication caching for this session.
    ///
    /// Clears any cached tokens and prevents further caching — both the
    /// in-memory store and the on-disk state file. Useful for scenarios
    /// requiring fresh authentication on every request.
    pub fn disable_auth_cache(&self) -> &Self {
        self.session.write().state.disable_auth_cache();
        self
    }

    /// Delete all locally cached credentials for this connection (in-memory
    /// and on-disk, including the discovery cache). Does not contact the
    /// cloud. Returns the on-disk paths that were actually removed.
    pub fn clear_auth_cache(&self) -> Vec<std::path::PathBuf> {
        self.session_write("clear_auth_cache")
            .state
            .clear_cache_files()
    }

    /// Revoke the connection's current token at Keystone and then purge the
    /// local cache, so the dead token can never be replayed.
    ///
    /// Returns `Ok(false)` when there was no token to revoke (nothing to do,
    /// not an error). A `404`/`401` response from Keystone (token already
    /// invalid) is treated as success. Any other error is propagated, but
    /// the local cache is cleared regardless — a token we just tried to kill
    /// must never be left cached as reusable.
    ///
    /// Builds the Keystone `DELETE /v3/auth/tokens` request directly here
    /// (rather than via the generated `osc identity auth token delete`
    /// command) with a correctly-lowercased `x-subject-token` header, so
    /// this does not depend on that command's header handling.
    #[cfg(feature = "identity")]
    pub async fn revoke_current_token(&self) -> Result<bool, OpenStackError> {
        use openstack_sdk_core::api::ApiError;

        if let Some(plugin) = self.oauth2_plugin() {
            return Ok(self.revoke_oauth2(plugin).await? == Some(true));
        }

        let Some(token) = self.get_auth_token() else {
            return match self.federated_plugin() {
                Some(plugin) => Ok(self.revoke_oauth2(plugin).await? == Some(true)),
                None => Ok(false),
            };
        };

        let header_value = HeaderValue::from_str(token.expose_secret())
            .map_err(|err| OpenStackError::from(ApiError::<RestError>::endpoint_builder(err)))?;
        let ep = crate::api::identity::v3::auth::token::delete::Request::builder()
            .header(HeaderName::from_static("x-subject-token"), header_value)
            .build()
            .map_err(|err| OpenStackError::from(ApiError::<RestError>::endpoint_builder(err)))?;

        let revoke_result = api::ignore(ep).query_async(self).await;

        let outcome = match revoke_result {
            Ok(()) => Ok(true),
            Err(ApiError::OpenStack { status, .. })
            | Err(ApiError::OpenStackService { status, .. })
            | Err(ApiError::OpenStackUnrecognized { status, .. })
                if status == StatusCode::UNAUTHORIZED || status == StatusCode::NOT_FOUND =>
            {
                debug!(
                    "Token was already invalid at revoke time (status {status}); treating as revoked"
                );
                Ok(true)
            }
            Err(source) => Err(OpenStackError::from(source)),
        };

        // A kept refresh token would log in again without asking.
        let provider = match self.federated_plugin() {
            Some(plugin) => self.revoke_oauth2(plugin).await,
            None => Ok(None),
        };

        // Always drop the local cache and the in-memory token, including on
        // the hard-error path: a token we just tried to kill must never be
        // reused, and a long-lived client should not keep reporting a dead
        // token as authenticated.
        self.clear_auth_cache();
        let _ = self.set_auth(Auth::None, true);

        let revoked = outcome?;
        Ok(revoked && provider? != Some(false))
    }

    /// Spawn a background task that proactively re-authenticates `margin`
    /// before the current token expires, so the request hot path rarely
    /// hits a 401 to begin with.
    ///
    /// This performs a full, non-interactive re-authentication — *not*
    /// token-exchange (`Self::reauth`, method=`token`). Keystone bakes the
    /// original token's expiry into any token minted via token-exchange
    /// (`keystone/auth/plugins/token.py`: `response_data.setdefault(
    /// 'expires_at', token.expires_at)`, deliberately, to stop callers from
    /// bumping expiry without reproving identity), so exchanging a token
    /// for a token never actually extends the session — it would produce a
    /// new token id with the exact same expiry as the one it replaced.
    /// Reproving identity is required, so this clears cached auth state and
    /// replays the credentials in `CloudConfig` (password / application
    /// credential / client credentials) through [`Self::authorize_with_auth_helper`]
    /// with [`Noop`] — deliberately never the configured interactive
    /// `auth_helper`, since a background task cannot block on a prompt.
    /// Clouds that need MFA/SSO/interactive input therefore don't renew
    /// here; they keep relying on the interactive 401 retry path when a
    /// user is actually present.
    ///
    /// Re-authentication is single-flighted with the 401 retry path through
    /// `reauth_lock`, so a concurrent 401 and a renewal wakeup never both
    /// re-authenticate at once.
    ///
    /// The task exits once it observes there is no `Auth::AuthToken` to
    /// renew (unauthenticated session), once the last `AsyncOpenStack`
    /// sharing this session is dropped, or when the returned handle is
    /// dropped.
    pub fn enable_auto_renew(&self, margin: std::time::Duration) -> RenewHandle {
        // Only `session` is held weakly — it's the field whose refcount
        // marks "is any AsyncOpenStack for this session still alive".
        // Everything else is cloned strong: none of it keeps `session`
        // alive, and the task needs it to build a short-lived client for
        // each wake-up without holding a strong `session` ref across the
        // (possibly hours-long) sleep in between.
        let weak_session: Weak<RwLock<session::SessionContext>> = Arc::downgrade(&self.session);
        let reqwest_client = self.client.clone();
        let config = self.config.clone();
        let auth_snapshot = Arc::clone(&self.auth_snapshot);
        let auth_helper = self.auth_helper.clone();
        let max_auth_retries = self.max_auth_retries;
        let reauth_lock = Arc::clone(&self.reauth_lock);
        let microversion_strategy = self.microversion_strategy;

        let join = tokio::spawn(async move {
            // Rebuilds a client around the currently-live `session` Arc, or
            // `None` once the last real `AsyncOpenStack` has been dropped.
            let upgrade = || {
                weak_session.upgrade().map(|session| AsyncOpenStack {
                    client: reqwest_client.clone(),
                    config: config.clone(),
                    session,
                    auth_snapshot: Arc::clone(&auth_snapshot),
                    auth_helper: auth_helper.clone(),
                    max_auth_retries,
                    reauth_lock: Arc::clone(&reauth_lock),
                    microversion_strategy,
                })
            };

            loop {
                let sleep_for = {
                    let Some(client) = upgrade() else { return };
                    let Auth::AuthToken(token) = &client.auth_snapshot.load().auth else {
                        return;
                    };
                    let Some(auth_info) = &token.auth_info else {
                        return;
                    };
                    auth_info
                        .token
                        .expires_at
                        .remaining()
                        .saturating_sub(margin)
                    // `client` (and its strong `session` ref) drops here,
                    // before the sleep below.
                };
                tokio::time::sleep(sleep_for).await;

                let Some(client) = upgrade() else { return };

                let seen_generation = client.auth_snapshot.load().auth_generation;
                let _guard = client.reauth_lock.lock().await;
                if client.auth_snapshot.load().auth_generation != seen_generation {
                    // Another task (401 retry or a previous renewal wakeup)
                    // already refreshed the token while we waited.
                    continue;
                }

                let scope = match AuthTokenScope::try_from(&client.config) {
                    Ok(s) => s,
                    Err(e) => {
                        warn!("background token renewal: cannot determine scope: {e}");
                        return;
                    }
                };

                // `authorize_with_auth_helper` re-processes the token
                // catalog, which wipes all previously-discovered service
                // endpoint versions (identity excepted) since a rescope may
                // land on a different project_id. This renewal keeps the
                // same scope, so remember what was discovered and redo it
                // below rather than silently losing it.
                let discovered_services = {
                    let session =
                        client.session_read("enable_auto_renew: snapshot discovered services");
                    session.catalog.discovered_service_types()
                };

                // Clear cached auth first: `authorize_with_auth_helper`
                // would otherwise happily rescope a still-cached token via
                // token-exchange, which (see doc comment above) preserves
                // the old expiry instead of extending it. Clearing forces
                // it down the real-credential path.
                {
                    let mut session = client.session_write("enable_auto_renew: clear state");
                    session.state.clear_all_auth();
                }
                match client
                    .authorize_with_auth_helper(Some(scope), &Noop::default(), true)
                    .await
                {
                    Ok(()) => {
                        for service_type in &discovered_services {
                            if let Err(e) = client
                                .discover_service_endpoint(&ServiceType::from(
                                    service_type.as_str(),
                                ))
                                .await
                            {
                                warn!(
                                    "background token renewal: failed to re-discover endpoint for {service_type}: {e}"
                                );
                            }
                        }
                        let expires_at =
                            if let Auth::AuthToken(t) = &client.auth_snapshot.load().auth {
                                t.auth_info.as_ref().map(|i| i.token.expires_at.to_string())
                            } else {
                                None
                            };
                        event!(
                            name: "token_renewed",
                            Level::DEBUG,
                            expires_at,
                            "Background token renewal succeeded"
                        )
                    }
                    Err(e) => {
                        warn!("background token renewal failed: {e}");
                        // Rate-limit retries; a subsequent 401 still falls
                        // back to the normal retry path in the meantime.
                        tokio::time::sleep(Duration::from_secs(30)).await;
                    }
                }
            }
        });
        RenewHandle(join)
    }

    /// Set the maximum number of retries on 401 responses.
    pub fn set_max_auth_retries(&mut self, n: u32) -> &mut Self {
        self.max_auth_retries = n;
        self
    }

    /// Set the auth helper used for 401 re-authentication.
    pub fn set_auth_helper<A>(&mut self, auth_helper: A)
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        self.auth_helper = Some(Arc::new(auth_helper));
    }

    /// Authorize against the cloud using provided credentials and get the session token with the
    /// auth helper that may be invoked to interactively ask for the credentials.
    pub async fn authorize_with_auth_helper<A>(
        &self,
        scope: Option<AuthTokenScope>,
        auth_helper: &A,
        renew_auth: bool,
    ) -> Result<(), OpenStackError>
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        let requested_scope =
            scope.map_or_else(|| AuthTokenScope::try_from(&self.config), |v| Ok(v.clone()))?;

        if let Some(plugin) = self.oauth2_plugin() {
            return self
                .authorize_oauth2(plugin, &requested_scope, auth_helper, renew_auth)
                .await;
        }

        if let Some(auth) = self.cached_auth_for_scope(&requested_scope, renew_auth) {
            // Valid authorization is already available and no renewal is required
            trace!("Auth already available");
            self.set_auth(Auth::AuthToken(Box::new(auth)), true)?;
        } else {
            // No valid authorization data is available in the state or
            // renewal is requested
            self.login(&requested_scope, auth_helper, renew_auth)
                .await?;
        }

        self.finalize_scope(&requested_scope).await?;
        self.apply_catalog_from_auth()
    }

    /// Step 1 of [`Self::authorize_with_auth_helper`]: look up a still-valid
    /// cached token for `requested_scope`. Returns `None` (forcing a fresh
    /// login/reauth) when nothing is cached or `renew_auth` was requested.
    fn cached_auth_for_scope(
        &self,
        requested_scope: &AuthTokenScope,
        renew_auth: bool,
    ) -> Option<AuthToken> {
        let mut session = self.session_write("authorize_with_auth_helper: get cache auth");
        let auth = session.state.get_scope_auth(requested_scope)?;
        if renew_auth { None } else { Some(auth) }
    }

    /// Step 2 of [`Self::authorize_with_auth_helper`], run when no usable
    /// cached auth was found: either reauthorize the currently held token
    /// into `requested_scope`, or perform a brand new login through a
    /// compiled-in or wasm auth plugin (handling an `AuthReceipt` retry).
    /// Sets the resulting auth on success.
    async fn login<A>(
        &self,
        requested_scope: &AuthTokenScope,
        auth_helper: &A,
        renew_auth: bool,
    ) -> Result<(), OpenStackError>
    where
        A: AuthHelper + Sync + Send + 'static,
    {
        // The auth_type is not necessarily a built-in one: it may be provided by an
        // external (wasm) plugin. A built-in name (or alias) is normalized to its
        // canonical form, anything else is passed through as is.
        let raw_auth_type = self.config.auth_type.as_deref().unwrap_or("v3password");
        let builtin_auth_type = AuthType::from_str(raw_auth_type).ok();
        let force_new_auth = matches!(builtin_auth_type, Some(AuthType::V3ApplicationCredential));
        let available_auth_opt = {
            let mut session = self.session_write("authorize_with_auth_helper: reauthz");
            session.state.get_any_valid_auth()
        };
        if let (Some(available_auth), false) = (available_auth_opt, force_new_auth) {
            // State contain valid authentication for different scope/unscoped. It is possible
            // to request new authz using this other auth
            trace!("Valid Auth is available for reauthz: {:?}", available_auth);
            let token_auth = self.reauth(&available_auth, requested_scope).await?;
            self.set_auth(token_auth.clone(), false)?;
            return Ok(());
        }

        // No auth/authz information available or force_new_auth. Proceed with new auth
        trace!("No Auth already available. Proceeding with new login");

        let auth_type: &str = match builtin_auth_type {
            Some(t) => t.as_str(),
            None => raw_auth_type,
        };
        // Find authenticator supporting the auth_type: a compiled-in
        // plugin first, then (if enabled) a loaded wasm plugin as a
        // fallback.
        let compiled_authenticator = find_auth_plugin(auth_type);
        #[cfg(feature = "wasm_plugins")]
        let wasm_authenticator: Option<Arc<dyn OpenStackAuthType>> =
            if compiled_authenticator.is_none() {
                match openstack_sdk_plugin_wasm::registry::lookup(auth_type) {
                    Ok(Some(p)) => Some(p as Arc<dyn OpenStackAuthType>),
                    Ok(None) => None,
                    Err(e) => {
                        warn!("Failed to look up wasm auth plugin for `{auth_type}`: {e}");
                        None
                    }
                }
            } else {
                None
            };
        #[cfg(not(feature = "wasm_plugins"))]
        let wasm_authenticator: Option<Arc<dyn OpenStackAuthType>> = None;

        let Some(authenticator) = compiled_authenticator
            .map(|a| a as &dyn OpenStackAuthType)
            .or(wasm_authenticator.as_deref())
        else {
            Err(AuthTokenError::IdentityMethod {
                auth_type: auth_type.into(),
            })?;
            unreachable!()
        };

        // OAuth2 renewal outlives the request: only compiled-in plugins have it.
        if let Some(flow) = compiled_authenticator
            .and_then(|a| a.oauth2())
            .filter(|f| f.is_federated())
        {
            let values = self
                .oauth2_values(&authenticator.requirements(None)?, auth_helper, renew_auth)
                .await?;
            let identity_url = self
                .get_service_endpoint(
                    &ServiceType::Identity,
                    Some(&ApiVersion::from(authenticator.api_version())),
                )
                .await?
                .url()
                .clone();
            let auth = self
                .federated_auth(flow, &identity_url, &values, auth_helper)
                .await?;
            return self.set_auth(auth, false);
        }

        // authenticate
        let auth_hints = self
            .config
            .auth_methods
            .as_ref()
            .map(|methods| serde_json::json!({"auth_methods": methods}));
        match authenticator
            .auth(
                &self.client,
                self.get_service_endpoint(
                    &ServiceType::Identity,
                    Some(&ApiVersion::from(authenticator.api_version())),
                )
                .await?
                .url(),
                &gather_auth_data(
                    &authenticator.requirements(auth_hints.as_ref())?,
                    &self.config,
                    auth_helper,
                )
                .await?,
                Some(requested_scope),
                auth_hints.as_ref(),
            )
            .await
        {
            Ok(token_auth) => {
                self.set_auth(token_auth.clone(), false)?;
                Ok(())
            }
            Err(AuthError::AuthReceipt(receipt)) => {
                // Auth Receipt is received
                // Find the receipt auth plugin
                // Convert the receipt into auth hints
                let auth_hints = serde_json::to_value(&receipt)?;
                // Authenticate
                let token_auth = token_receipt::PLUGIN
                    .auth(
                        &self.client,
                        self.get_service_endpoint(
                            &ServiceType::Identity,
                            Some(&ApiVersion::from(authenticator.api_version())),
                        )
                        .await?
                        .url(),
                        &gather_auth_data(
                            &token_receipt::PLUGIN.requirements(Some(&auth_hints))?,
                            &self.config,
                            auth_helper,
                        )
                        .await?,
                        Some(requested_scope),
                        Some(&auth_hints),
                    )
                    .await?;
                self.set_auth(token_auth.clone(), false)?;
                Ok(())
            }
            Err(other) => Err(other.into()),
        }
    }

    /// Step 3 of [`Self::authorize_with_auth_helper`]: given whatever auth
    /// is now held (from cache, reauth, or a fresh login), make sure it is
    /// resolved to `requested_scope` and cached under that scope. An
    /// unscoped token also gets cached under its resolved scope; a token
    /// that's already scoped correctly is just saved as-is.
    async fn finalize_scope(&self, requested_scope: &AuthTokenScope) -> Result<(), OpenStackError> {
        let auth_opt = {
            let session = self.session_read("authorize_with_auth_helper: get auth");
            session.auth.clone()
        };
        let Auth::AuthToken(token_auth) = &auth_opt else {
            return Err(OpenStackError::NoAuth);
        };
        // When unscoped auth is requested (maybe by not specifying the scope) we expect that
        // the Authenticator returns the necessary scope (i.e. for ApplicationCredentials it is
        // not possible to request scope, but the Keystone manages the scope) or unscoped.
        // In this case we just save the auth as unscoped (in addition to what was done above).
        // Otherwise we should rescope.

        if token_auth.auth_info.is_none() {
            let mut resolved_token = token_auth.clone();
            let token_info = self.fetch_token_info(token_auth.token.clone()).await?;
            resolved_token.auth_info = Some(token_info.clone());
            let scope = AuthTokenScope::from(&token_info);

            // Save unscoped token in the cache
            {
                let mut session =
                    self.session_write("authorize_with_auth_helper: set unscoped cache");
                session.state.set_scope_auth(&scope, &resolved_token);
            }
        }

        if *requested_scope != AuthTokenScope::Unscoped
            && !token_auth
                .auth_info
                .as_ref()
                .map(AuthTokenScope::from)
                .is_some_and(|scope| requested_scope.matches(&scope))
        {
            // And now time to rescope the token
            let token_auth = self.reauth(token_auth, requested_scope).await?;
            self.set_auth(token_auth.clone(), false)?;
        } else {
            // Client may not specify the target scope expecting the mapping to set
            // the proper token. Save the auth as unscope (similarly to the AppCred
            // handling).
            {
                let mut session = self.session_write("authorize_with_auth_helper: set unscoped");
                session
                    .state
                    .set_scope_auth(&AuthTokenScope::Unscoped, token_auth);
            }
        }
        Ok(())
    }

    /// Step 4 of [`Self::authorize_with_auth_helper`]: project the now
    /// finalized auth's token catalog into the session's [`Catalog`].
    fn apply_catalog_from_auth(&self) -> Result<(), OpenStackError> {
        let mut session = self.session_write("authorize_with_auth_helper: process catalog");
        let auth_data = match &session.auth {
            Auth::AuthToken(token_data) => match &token_data.auth_info {
                Some(ad) => ad.clone(),
                _ => return Err(OpenStackError::NoAuth),
            },
            _ => return Err(OpenStackError::NoAuth),
        };
        if let Some(project) = &auth_data.token.project {
            session.catalog.set_project_id(project.id.clone());
            session.catalog.configure(&self.config)?;
        }
        if let Some(endpoints) = &auth_data.token.catalog {
            session.catalog.process_catalog_endpoints(endpoints)?;
        } else {
            error!("No catalog information");
        }
        Ok(())
    }

    /// Look for a version document listing `version` above the current
    /// service endpoint.
    ///
    /// A versioned URL (i.e. `/v3/`) only describes its own version, other
    /// major versions of the service are listed by the parent documents.
    /// Only a document providing the requested version is added to the
    /// catalog. Returns `true` when such document has been found.
    async fn discover_version_at_parent(
        &self,
        service_type: &ServiceType,
        version: &ApiVersion,
    ) -> bool {
        let (current, region, auth) = {
            let session = self.session_read("discover_version_at_parent: get ep");
            if !session.catalog.discovery_allowed(service_type.to_string()) {
                return false;
            }
            let region = session
                .region_name
                .clone()
                .or_else(|| self.config.region_name.clone());
            let current = session
                .catalog
                .get_service_endpoint(
                    service_type.to_string(),
                    None,
                    region.as_ref(),
                    self.config.interface.as_ref(),
                )
                .map(|ep| ep.url().clone());
            (current, region, session.auth.clone())
        };
        let Ok(mut try_url) = current else {
            return false;
        };
        let interface = self.config.interface.as_deref();

        while try_url.path() != "/" {
            match try_url.path_segments_mut() {
                // Drop the last segment keeping the trailing "/"
                Ok(mut segments) => {
                    segments.pop_if_empty().pop().push("");
                }
                Err(()) => return false,
            }
            let Ok(uri) = query::url_to_http_uri(try_url.clone()) else {
                return false;
            };
            let req = http::Request::builder().method(http::Method::GET).uri(uri);
            let rsp = match self.rest_with_auth_async(req, Vec::new(), &auth).await {
                Ok(rsp) => rsp,
                Err(err) => {
                    debug!(
                        "Error querying {} for the version discovery: {}",
                        try_url, err
                    );
                    continue;
                }
            };

            let mut session = self.session_write("discover_version_at_parent: process");
            let mut catalog = session.catalog.clone();
            let found = catalog
                .process_endpoint_discovery(
                    service_type,
                    &try_url,
                    rsp.body(),
                    region.as_deref(),
                    interface,
                )
                .is_ok()
                && catalog
                    .get_service_endpoint(
                        service_type.to_string(),
                        Some(version),
                        region.as_deref(),
                        interface,
                    )
                    .is_ok();
            if found {
                debug!(
                    "Found version {} of `{}` at {}",
                    version, service_type, try_url
                );
                // The cache holds a single document per service. Only replace it
                // when the new one does not lose any major version known before.
                let keeps_known = session
                    .catalog
                    .parse_endpoint_discovery(
                        service_type,
                        &try_url,
                        rsp.body(),
                        region.as_deref(),
                        interface,
                    )
                    .is_ok_and(|document| {
                        (1..=u8::MAX)
                            .map(|major| ApiVersion::new(major, 0))
                            .filter(|known| {
                                session
                                    .catalog
                                    .get_service_endpoint(
                                        service_type.to_string(),
                                        Some(known),
                                        region.as_deref(),
                                        interface,
                                    )
                                    .is_ok()
                            })
                            .all(|known| {
                                document
                                    .get_by_version(Some(&known), region.as_deref(), interface)
                                    .is_some()
                            })
                    });
                session.catalog = catalog;
                if keeps_known {
                    session.state.set_discovery_cache(
                        &service_type.to_string(),
                        region.as_deref(),
                        interface,
                        try_url.as_str(),
                        rsp.body().to_vec(),
                    );
                }
                return true;
            }
        }
        false
    }

    /// Perform version discovery of a service
    #[instrument(skip(self))]
    pub async fn discover_service_endpoint(
        &self,
        service_type: &ServiceType,
    ) -> Result<(), OpenStackError> {
        let ep_opt = {
            let session = self.session_read("discover_service_endpoint: get ep");
            let region = session
                .region_name
                .as_ref()
                .or(self.config.region_name.as_ref());
            session
                .catalog
                .get_service_endpoint(
                    service_type.to_string(),
                    None,
                    region,
                    self.config.interface.as_ref(),
                )
                .ok()
                .cloned()
        };

        let ep = match ep_opt {
            Some(e) => e,
            None => return Ok(()),
        };

        let discovery_allowed = {
            let session = self.session_read("discover_service_endpoint: check discovery");
            session.catalog.discovery_allowed(service_type.to_string())
        };
        if !discovery_allowed {
            return Ok(());
        }

        let region = {
            let session = self.session_read("discover_service_endpoint: get region for cache");
            session
                .region_name
                .as_deref()
                .or(self.config.region_name.as_deref())
                .map(|s| s.to_string())
        };
        let interface = self.config.interface.clone();

        // Try the on-disk discovery cache first: version discovery results almost
        // never change for a given cloud, so a fresh cache hit lets a one-shot CLI
        // invocation skip the HTTP round-trip entirely.
        let cached = {
            let session = self.session_read("discover_service_endpoint: check cache");
            session.state.get_discovery_cache(
                &service_type.to_string(),
                region.as_deref(),
                interface.as_deref(),
            )
        };
        if let Some((cached_url, cached_data)) = cached
            && let Ok(url) = url::Url::parse(&cached_url)
        {
            let ok = {
                let mut session =
                    self.session_write("discover_service_endpoint: process cached catalog");
                session
                    .catalog
                    .process_endpoint_discovery(
                        service_type,
                        &url,
                        &Bytes::from(cached_data),
                        region.as_deref(),
                        interface.as_deref(),
                    )
                    .is_ok()
            };
            if ok {
                debug!(
                    "Restored `{}` endpoint version discovery from cache",
                    service_type
                );
                return Ok(());
            }
            debug!(
                "Discovery cache entry for `{}` was unusable; falling back to live discovery",
                service_type
            );
        }

        info!("Performing `{}` endpoint version discovery", service_type);

        let orig_url = ep.url().clone();
        let mut try_url = ep.url().clone();
        // Version discovery document must logically end with "/" since API url goes even
        // deeper.
        try_url
            .path_segments_mut()
            .map_err(|_| CatalogError::cannot_be_base(ep.url()))?
            .pop_if_empty()
            .push("");
        let mut max_depth = 10;
        loop {
            let req = http::Request::builder()
                .method(http::Method::GET)
                .uri(query::url_to_http_uri(try_url.clone())?);

            let auth = {
                let session =
                    self.session_read("discover_service_endpoint: get auth for discovery");
                session.auth.clone()
            };
            match self.rest_with_auth_async(req, Vec::new(), &auth).await {
                Ok(rsp) => {
                    if rsp.status() != StatusCode::NOT_FOUND {
                        let region = {
                            let session =
                                self.session_read("discover_service_endpoint: get region");
                            session
                                .region_name
                                .as_deref()
                                .or(self.config.region_name.as_deref())
                                .map(|s| s.to_string())
                        };
                        let ok = {
                            let mut session =
                                self.session_write("discover_service_endpoint: process catalog");
                            session
                                .catalog
                                .process_endpoint_discovery(
                                    service_type,
                                    &try_url,
                                    rsp.body(),
                                    region.as_deref(),
                                    self.config.interface.as_ref(),
                                )
                                .is_ok()
                        };
                        if ok {
                            debug!("Finished service version discovery at {}", try_url.as_str());
                            debug!("catalog {:?}", self.session.read().catalog.clone());
                            {
                                let session =
                                    self.session_read("discover_service_endpoint: persist cache");
                                session.state.set_discovery_cache(
                                    &service_type.to_string(),
                                    region.as_deref(),
                                    interface.as_deref(),
                                    try_url.as_str(),
                                    rsp.body().to_vec(),
                                );
                            }
                            return Ok(());
                        }
                    }
                }
                Err(err) => {
                    error!(
                        "Error querying {} for the version discovery. It is most likely a misconfiguration on the cloud side. {}",
                        try_url.as_str(),
                        err
                    );
                }
            };
            if try_url.path() != "/" {
                // We are not at the root yet and have not found a
                // valid version document so far, try one level up
                try_url
                    .path_segments_mut()
                    .map_err(|_| CatalogError::cannot_be_base(&orig_url))?
                    .pop();
            } else {
                return Err(OpenStackError::Discovery {
                    service: service_type.to_string(),
                    url: orig_url.into(),
                    msg: match service_type {
                        ServiceType::Identity => "Service is not working.".into(),
                        _ => "No Version document found. Either service is not supporting version discovery, or API is not working".into(),
                    }
                });
            }

            max_depth -= 1;
            if max_depth == 0 {
                break;
            }
        }
        Err(OpenStackError::Discovery {
            service: service_type.to_string(),
            url: orig_url.into(),
            msg: "Unknown".into(),
        })
    }

    /// Fetch auth catalog using current session token and update session catalog.
    ///
    /// This retrieves the service catalog from the Identity API using the
    /// `GET /v3/auth/catalog` endpoint and updates the session's catalog with
    /// the fetched endpoints. Useful when the token was obtained without a
    /// catalog or when the catalog needs to be refreshed.
    ///
    /// Updates `session.catalog` and `authz.auth_info.token.catalog` in memory.
    /// If `persist` is `true`, also persists to the on-disk auth cache via
    /// [`State::set_scope_auth`].
    pub async fn fetch_auth_catalog(&self, persist: bool) -> OpenStackResult<()> {
        self.refresh_catalog().await?;
        if persist {
            self.persist_catalog_to_cache();
        }
        Ok(())
    }

    /// Updates session catalog from the /v3/auth/catalog endpoint without
    /// persisting to the on-disk auth cache.
    async fn refresh_catalog(&self) -> OpenStackResult<()> {
        let mut catalog: Catalog = {
            let session = self.session_read("refresh_catalog");
            session.catalog.clone()
        };
        catalog.read_auth_catalog_async(self).await?;
        let mut session = self.session_write("refresh_catalog: update");

        // Update session catalog
        session.catalog = catalog.clone();

        // Update auth token's catalog
        if let Auth::AuthToken(authz) = &mut session.auth
            && let Some(ref mut auth_info) = authz.auth_info
        {
            auth_info.token.catalog = catalog.get_token_catalog();
        }
        Ok(())
    }

    /// Persist the session's updated catalog to the on-disk auth cache.
    fn persist_catalog_to_cache(&self) {
        let mut session = self.session_write("persist_catalog_to_cache");

        if let Auth::AuthToken(authz) = &session.auth {
            let scope = authz.get_scope();
            let authz_clone = authz.clone();
            session.state.set_scope_auth(&scope, &authz_clone);
        }
    }

    /// Return catalog information given in the token
    pub fn get_token_catalog(&self) -> Option<Vec<ServiceEndpoints>> {
        let session = self.session.read();
        session.catalog.get_token_catalog()
    }

    /// Return current authentication information
    pub fn get_auth_info(&self) -> Option<AuthResponse> {
        let session = self.session.read();
        match &session.auth {
            Auth::AuthToken(token) => token.auth_info.clone(),
            Auth::Bearer(bearer) => oauth2::bearer_info(bearer),
            _ => None,
        }
    }

    /// Return current authentication status
    ///
    /// Offset can be used to calculate imminent expiration.
    pub fn get_auth_state(&self, offset: Option<std::time::Duration>) -> Option<AuthState> {
        let session = self.session.read();
        match &session.auth {
            Auth::AuthToken(token) => Some(token.get_state(offset)),
            Auth::Bearer(bearer) => Some(oauth2::bearer_state(bearer, offset)),
            _ => None,
        }
    }

    /// Return the path to the on-disk auth cache file in use for the current
    /// connection, if the on-disk cache is enabled.
    pub fn get_auth_cache_file(&self) -> Option<std::path::PathBuf> {
        if self.oauth2_plugin().is_some() {
            let store = self
                .session_write("get_auth_cache_file")
                .state
                .token_store();
            return store.path().map(PathBuf::from);
        }
        let session = self.session.read();
        session.state.cache_file_path()
    }

    /// Set the region name for endpoint resolution.
    ///
    /// This overrides the region from `CloudConfig` at runtime without requiring
    /// re-authentication. The token's service catalog already contains endpoints
    /// for all regions, so switching region only changes which endpoint is selected.
    pub fn set_region_name(&self, region: String) -> Result<(), OpenStackError> {
        let mut session = self.session_write("set_region_name");
        session.region_name = Some(region);
        Ok(())
    }

    /// Return the current effective region name.
    ///
    /// Returns the runtime override (if set via [`set_region_name`]) or falls back
    /// to the region from [`CloudConfig`].
    pub fn get_region_name(&self) -> Option<String> {
        let session = self.session.read();
        session
            .region_name
            .clone()
            .or_else(|| self.config.region_name.clone())
    }

    /// List available regions from catalog endpoints.
    ///
    /// Collects unique region names from both the service catalog and any
    /// discovered version endpoints.
    pub fn get_available_regions(&self) -> Option<Vec<String>> {
        let session = self.session.read();
        let regions = session.catalog.get_regions();
        if regions.is_empty() {
            None
        } else {
            Some(regions)
        }
    }

    /// Return current authentication token
    pub fn get_auth_token(&self) -> Option<SecretString> {
        let session = self.session.read();
        match &session.auth {
            Auth::AuthToken(token) => Some(token.token.clone()),
            Auth::Bearer(bearer) => Some(bearer.token.clone()),
            _ => None,
        }
    }

    /// Perform token introspection call
    pub async fn fetch_token_info(
        &self,
        token: SecretString,
    ) -> Result<AuthResponse, OpenStackError> {
        let auth_ep = build_token_info_endpoint(token.expose_secret())?;
        let rsp = raw(auth_ep).query_async(self).await?;
        let data: AuthResponse = serde_json::from_slice(rsp.body())?;
        Ok(data)
    }

    /// Perform HTTP request with given request and return raw response.
    #[instrument(name="request", skip_all, fields(http.uri = request.url().as_str(), http.method = request.method().as_str(), openstack.ver=request.headers().get("openstack-api-version").map(|v| v.to_str().unwrap_or(""))))]
    async fn execute_request(&self, request: Request) -> Result<Response, reqwest::Error> {
        info!("Sending request {:?}", request);
        let url = request.url().clone();
        let method = request.method().clone();

        if enabled!(Level::TRACE)
            && request.headers().get(header::CONTENT_TYPE)
                == Some(&HeaderValue::from_static("application/json"))
        {
            // Body may contain sensitive info - censor it but only when trace is on
            request
                .body()
                .and_then(|body| body.as_bytes())
                .and_then(|bytes| String::from_utf8(bytes.to_vec()).ok())
                .inspect(|rq| {
                    let censored = self
                        .config
                        .get_sensitive_values()
                        .iter()
                        .fold(rq.clone(), |sanitized, &secret| {
                            sanitized.replace(secret, "<CENSORED>")
                        });
                    trace!("Request Body: {:?}", censored);
                });
        }

        let start = SystemTime::now();
        let rsp = self.client.execute(request).await?;
        let elapsed = SystemTime::now().duration_since(start).unwrap_or_default();
        event!(
            name: "http_request",
            Level::INFO,
            url=url.as_str(),
            duration_ms=elapsed.as_millis(),
            status=rsp.status().as_u16(),
            method=method.as_str(),
            request_id=rsp.headers().get("x-openstack-request-id").map(|v| v.to_str().unwrap_or("")),
            "Request completed with status {}",
            rsp.status(),
        );
        Ok(rsp)
    }

    /// Perform a REST query with a given auth.
    async fn rest_with_auth_async(
        &self,
        mut request: http::request::Builder,
        body: Vec<u8>,
        auth: &Auth,
    ) -> Result<HttpResponse<Bytes>, api::ApiError<<Self as api::RestClient>::Error>> {
        use futures_util::TryFutureExt;
        let call = || async {
            if let Some(headers) = request.headers_mut() {
                auth.set_header(headers)?;
            }
            let http_request = request.body(body)?;
            let request: reqwest::Request = http_request.try_into()?;
            let rsp = self.execute_request(request).await?;
            let mut http_rsp = HttpResponse::builder()
                .status(rsp.status())
                .version(rsp.version());
            if let Some(headers) = http_rsp.headers_mut() {
                headers.extend(rsp.headers().clone())
            }
            Ok(http_rsp.body(rsp.bytes().await?)?)
        };
        call().map_err(api::ApiError::client).await
    }

    /// Perform a REST query with a given auth (streaming body).
    async fn rest_with_auth_read_body_async(
        &self,
        mut request: http::request::Builder,
        body_read: BoxedAsyncRead,
        auth: &Auth,
    ) -> Result<HttpResponse<Bytes>, api::ApiError<<Self as api::RestClient>::Error>> {
        use futures_util::TryFutureExt;
        let call = || async {
            if let Some(headers) = request.headers_mut() {
                auth.set_header(headers)?;
            }
            let stream = codec::FramedRead::new(body_read.compat(), codec::BytesCodec::new())
                .map_ok(|b| b.freeze());
            let http_request = request.body(reqwest::Body::wrap_stream(stream))?;
            let request: reqwest::Request = http_request.try_into()?;
            let rsp = self.execute_request(request).await?;
            let mut http_rsp = HttpResponse::builder()
                .status(rsp.status())
                .version(rsp.version());
            if let Some(headers) = http_rsp.headers_mut() {
                headers.extend(rsp.headers().clone())
            }
            Ok(http_rsp.body(rsp.bytes().await?)?)
        };
        call().map_err(api::ApiError::client).await
    }

    /// Perform a REST query with a given auth and return AsyncRead.
    async fn download_with_auth_async(
        &self,
        mut request: http::request::Builder,
        body: Vec<u8>,
        auth: &Auth,
    ) -> Result<(HeaderMap, BoxedAsyncRead), api::ApiError<<Self as api::RestClient>::Error>> {
        use futures_util::TryFutureExt;
        let call = || async {
            if let Some(headers) = request.headers_mut() {
                auth.set_header(headers)?;
            }
            let http_request = request.body(body)?;
            let request: reqwest::Request = http_request.try_into()?;
            let uri = request.url().as_str().parse::<http::Uri>().ok();
            let rsp = self.execute_request(request).await?;

            // An error body must not be handed out as the downloaded content
            if !rsp.status().is_success() {
                let mut error_rsp = HttpResponse::builder().status(rsp.status());
                if let Some(headers) = error_rsp.headers_mut() {
                    headers.extend(rsp.headers().clone());
                }
                return Ok(Err((error_rsp.body(rsp.bytes().await?)?, uri)));
            }

            let mut resp_headers = HeaderMap::new();
            for (key, value) in rsp.headers() {
                resp_headers.insert(key, value.clone());
            }
            let boxed_async_read = BoxedAsyncRead::new(
                rsp.bytes_stream()
                    .map_err(|orig| {
                        let kind = if orig.is_timeout() {
                            IoErrorKind::TimedOut
                        } else {
                            IoErrorKind::Other
                        };
                        IoError::new(kind, orig)
                    })
                    .into_async_read(),
            );
            Ok::<_, RestError>(Ok((resp_headers, boxed_async_read)))
        };
        match call().map_err(api::ApiError::client).await? {
            Ok(download) => Ok(download),
            Err((rsp, uri)) => {
                api::check_response_error::<Self>(&rsp, uri)?;
                // Not reachable: the check fails for every non success status
                Err(api::ApiError::Session {
                    msg: format!("unexpected download status {}", rsp.status()),
                })
            }
        }
    }
}

#[cfg(test)]
mod tests {

    use httpmock::MockServer;
    use secrecy::ExposeSecret;
    use serde_json::json;

    use openstack_sdk_core::api::{AsyncClient, RestClient};
    use openstack_sdk_core::catalog::Catalog;

    use super::*;
    use crate::config::Auth as ConfigAuth;
    use openstack_sdk_auth_core::AuthPluginRegistration;

    /// Create a minimal AsyncOpenStack for testing 401 retry logic.
    /// Bypasses live identity server and discovery.
    fn create_test_client(
        server: &MockServer,
        token: &str,
        max_retries: u32,
        auth_helper: Option<Arc<dyn AuthHelper>>,
    ) -> AsyncOpenStack {
        let base_url = url::Url::parse(&server.base_url()).unwrap();

        let config = CloudConfig {
            auth: Some(ConfigAuth {
                auth_url: Some(base_url.as_str().to_string()),
                project_id: Some("test-project".into()),
                ..Default::default()
            }),
            region_name: Some("RegionOne".into()),
            ..Default::default()
        };

        let token_info = AuthResponse {
            token: openstack_sdk_auth_core::types::TokenInfo {
                expires_at: openstack_sdk_auth_core::types::TokenTimestamp::now()
                    + std::time::Duration::from_secs(3600),
                project: Some(openstack_sdk_auth_core::types::Project {
                    id: Some("test-project".into()),
                    name: Some("TestProject".into()),
                    domain: None,
                }),
                user: openstack_sdk_auth_core::types::User {
                    id: "test-user".into(),
                    name: "test-user".into(),
                    domain: None,
                    password_expires_at: None,
                },
                ..Default::default()
            },
        };

        let auth = Auth::AuthToken(Box::new(openstack_sdk_auth_core::AuthToken {
            token: SecretString::from(token),
            auth_info: Some(token_info),
        }));

        let mut catalog = Catalog::default();
        catalog
            .register_catalog_endpoint(
                "identity",
                base_url.as_str(),
                Some("RegionOne"),
                Some("public"),
            )
            .unwrap();

        let mut state = session::state::State::new();
        state.set_auth_hash_key("0");

        let session_ctx = session::SessionContext {
            auth,
            catalog,
            state,
            region_name: None,
            auth_generation: 0,
        };
        let auth_snapshot = Arc::new(ArcSwap::new(Arc::new(AuthSnapshot::from(&session_ctx))));

        AsyncOpenStack {
            client: reqwest::Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
            config,
            session: Arc::new(RwLock::new(session_ctx)),
            auth_snapshot,
            auth_helper,
            max_auth_retries: max_retries,
            reauth_lock: Arc::new(tokio::sync::Mutex::new(())),
            microversion_strategy: MicroVersionStrategy::default(),
        }
    }

    /// Authenticator for an `auth_type` unknown to [`AuthType`]. Always fails
    /// with a marker error so tests can tell it was actually invoked.
    struct CustomAuthType;

    static CUSTOM_AUTH_PLUGIN: CustomAuthType = CustomAuthType;
    inventory::submit! {
        AuthPluginRegistration { method: &CUSTOM_AUTH_PLUGIN }
    }

    #[async_trait::async_trait]
    impl OpenStackAuthType for CustomAuthType {
        fn get_supported_auth_methods(&self) -> Vec<&'static str> {
            vec!["test-custom-auth"]
        }

        fn requirements(
            &self,
            _hints: Option<&serde_json::Value>,
        ) -> Result<serde_json::Value, AuthError> {
            Ok(json!({"type": "object", "properties": {}}))
        }

        fn api_version(&self) -> (u8, u8) {
            (3, 0)
        }

        async fn auth(
            &self,
            _http_client: &reqwest::Client,
            _identity_url: &url::Url,
            _values: &HashMap<String, SecretString>,
            _scope: Option<&AuthTokenScope>,
            _hints: Option<&serde_json::Value>,
        ) -> Result<Auth, AuthError> {
            Err(AuthError::AuthValueNotSupplied(
                "custom-auth-invoked".into(),
            ))
        }
    }

    /// An `auth_type` that is not a built-in [`AuthType`] must still reach a
    /// plugin registered for it instead of failing with `IdentityMethod`.
    #[tokio::test]
    async fn test_login_custom_auth_type_reaches_plugin() {
        let server = MockServer::start_async().await;
        let mut client = create_test_client(&server, "unused", 0, None);
        client.config.auth_type = Some("test-custom-auth".into());

        let err = client
            .login(&AuthTokenScope::Unscoped, &Noop::default(), false)
            .await
            .unwrap_err();
        assert!(
            matches!(
                &err,
                OpenStackError::AuthError { source: AuthError::AuthValueNotSupplied(m) } if m == "custom-auth-invoked"
            ),
            "custom auth plugin was not invoked: {err:?}"
        );
    }

    /// An `auth_type` nobody provides is still reported as `IdentityMethod`
    /// carrying the original name.
    #[tokio::test]
    async fn test_login_unknown_auth_type_errors() {
        let server = MockServer::start_async().await;
        let mut client = create_test_client(&server, "unused", 0, None);
        client.config.auth_type = Some("no-such-auth".into());

        let err = client
            .login(&AuthTokenScope::Unscoped, &Noop::default(), false)
            .await
            .unwrap_err();
        assert!(
            err.to_string().contains("no-such-auth"),
            "unexpected error: {err:?}"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_401_no_retry_on_success() {
        let server = MockServer::start_async().await;

        let mock = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "old-token");
                then.status(StatusCode::OK).body("{\"result\": \"ok\"}");
            })
            .await;

        let client = create_test_client(&server, "old-token", 1, None);

        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()));

        let result = client.rest_async(request, Vec::new()).await;
        assert!(result.is_ok());
        assert_eq!(result.as_ref().unwrap().status(), StatusCode::OK);
        mock.assert_async().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_401_retry_succeeds() {
        let server = MockServer::start_async().await;

        // First call: API returns 401 for old token
        let mock_401 = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "old-token");
                then.status(StatusCode::UNAUTHORIZED)
                    .body(r#"{"error": {"message": "Unauthorized"}, "message": "Unauthorized"}"#);
            })
            .await;

        // Re-auth: identity returns new token
        let expires = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)).to_string();
        let mock_reauth = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::POST).path("/auth/tokens");
                then.status(StatusCode::CREATED)
                    .header("x-subject-token", "new-token")
                    .json_body(json!({
                        "token": {
                            "id": "token-id",
                            "name": "token-name",
                            "expires_at": &expires,
                            "project": {
                                "id": "test-project",
                                "name": "TestProject"
                            },
                            "user": {
                                "id": "test-user",
                                "name": "test-user"
                            }
                        }
                    }));
            })
            .await;

        // Second call: API returns 200 for new token
        let mock_200 = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "new-token");
                then.status(StatusCode::OK).body("{\"result\": \"ok\"}");
            })
            .await;

        let client = create_test_client(&server, "old-token", 1, None);

        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()));

        let result = client.rest_async(request, Vec::new()).await;
        assert!(result.is_ok(), "expected Ok, got {:?}", result);
        assert_eq!(result.as_ref().unwrap().status(), StatusCode::OK);

        // Verify the correct sequence: 401 → re-auth → 200
        mock_401.assert_async().await;
        mock_reauth.assert_async().await;
        mock_200.assert_async().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_401_non_401_not_retried() {
        let server = MockServer::start_async().await;

        let mock = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET).path("/api/test");
                then.status(StatusCode::INTERNAL_SERVER_ERROR)
                    .body(r#"{"error": {"message": "Server Error"}, "message": "Server Error"}"#);
            })
            .await;

        let client = create_test_client(&server, "old-token", 5, None);

        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()));

        let result = client.rest_async(request, Vec::new()).await;
        assert!(result.is_ok());
        assert_eq!(
            result.as_ref().unwrap().status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
        mock.assert_async().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_401_max_retries_zero() {
        let server = MockServer::start_async().await;

        let mock = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "old-token");
                then.status(StatusCode::UNAUTHORIZED)
                    .body(r#"{"error": {"message": "Unauthorized"}, "message": "Unauthorized"}"#);
            })
            .await;

        let client = create_test_client(&server, "old-token", 0, None);

        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()));

        let result = client.rest_async(request, Vec::new()).await;
        assert!(result.is_ok());
        assert_eq!(result.as_ref().unwrap().status(), StatusCode::UNAUTHORIZED);
        mock.assert_async().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_concurrent_requests() {
        let server = MockServer::start_async().await;

        let mock = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "shared-token");
                then.status(StatusCode::OK).body("{\"result\": \"ok\"}");
            })
            .await;

        let client = create_test_client(&server, "shared-token", 0, None);

        // Spawn multiple concurrent requests sharing the same client
        let futures = (0..5)
            .map(|i| {
                let client = client.clone();
                let base_url = server.base_url();
                async move {
                    let request = http::Request::builder()
                        .method(http::Method::GET)
                        .uri(format!("{}/api/test?i={}", base_url, i));
                    client.rest_async(request, Vec::new()).await
                }
            })
            .collect::<Vec<_>>();

        let results = futures::future::join_all(futures).await;
        for r in results {
            assert!(r.is_ok(), "expected Ok, got {:?}", r);
            assert_eq!(r.unwrap().status(), StatusCode::OK);
        }
        mock.assert_calls(5);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_clone_shares_session() {
        let server = MockServer::start_async().await;

        let _mock = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "shared-token");
                then.status(StatusCode::OK).body("{\"result\": \"ok\"}");
            })
            .await;

        let client = create_test_client(&server, "shared-token", 0, None);

        // Verify both original and clone share the same token
        assert_eq!(
            client.get_auth_token().unwrap().expose_secret(),
            "shared-token"
        );

        let clone = client.clone();
        assert_eq!(
            clone.get_auth_token().unwrap().expose_secret(),
            "shared-token"
        );

        // Both should be able to make requests
        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()));
        let result = client.rest_async(request, Vec::new()).await;
        assert!(result.is_ok());

        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()));
        let result = clone.rest_async(request, Vec::new()).await;
        assert!(result.is_ok());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_retry_token_update_visible_to_clone() {
        let server = MockServer::start_async().await;

        // First call: returns 401 for old token
        let mock_401 = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "old-token");
                then.status(StatusCode::UNAUTHORIZED)
                    .body(r#"{"error": {"message": "Unauthorized"}, "message": "Unauthorized"}"#);
            })
            .await;

        // Re-auth: identity returns new token
        let expires = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)).to_string();
        let _mock_reauth = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::POST).path("/auth/tokens");
                then.status(StatusCode::CREATED)
                    .header("x-subject-token", "new-token")
                    .json_body(json!({
                        "token": {
                            "id": "token-id",
                            "expires_at": &expires,
                            "project": { "id": "test-project", "name": "TestProject" },
                            "user": { "id": "test-user", "name": "test-user" }
                        }
                    }));
            })
            .await;

        // Subsequent calls: use new token
        let mock_new = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "new-token");
                then.status(StatusCode::OK).body("{\"result\": \"ok\"}");
            })
            .await;

        let client = create_test_client(&server, "old-token", 1, None);
        let clone = client.clone();

        // Original client triggers 401 → re-auth → 200
        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()));
        let result = client.rest_async(request, Vec::new()).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().status(), StatusCode::OK);

        // Clone should now also have the new token (shared session)
        assert_eq!(clone.get_auth_token().unwrap().expose_secret(), "new-token");

        // Clone should use the new token successfully
        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()));
        let result = clone.rest_async(request, Vec::new()).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().status(), StatusCode::OK);

        mock_401.assert_async().await;
        mock_new.assert_calls(2);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_multiple_clones_concurrent_with_retry() {
        let server = MockServer::start_async().await;

        // 401 for old token on all clones
        let _mock_401 = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "old-token");
                then.status(StatusCode::UNAUTHORIZED)
                    .body(r#"{"error": {"message": "Unauthorized"}, "message": "Unauthorized"}"#);
            })
            .await;

        // Re-auth: identity returns new token
        let expires = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)).to_string();
        let _mock_reauth = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::POST).path("/auth/tokens");
                then.status(StatusCode::CREATED)
                    .header("x-subject-token", "new-token")
                    .json_body(json!({
                        "token": {
                            "id": "token-id",
                            "expires_at": &expires,
                            "project": { "id": "test-project", "name": "TestProject" },
                            "user": { "id": "test-user", "name": "test-user" }
                        }
                    }));
            })
            .await;

        // Subsequent calls with new token
        let _mock_new = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "new-token");
                then.status(StatusCode::OK).body("{\"result\": \"ok\"}");
            })
            .await;

        let client = create_test_client(&server, "old-token", 1, None);

        // Spawn 3 clones, each triggering 401 → re-auth → 200
        let futures = (0..3)
            .map(|i| {
                let client = client.clone();
                let base_url = server.base_url();
                async move {
                    let request = http::Request::builder()
                        .method(http::Method::GET)
                        .uri(format!("{}/api/test?i={}", base_url, i));
                    client.rest_async(request, Vec::new()).await
                }
            })
            .collect::<Vec<_>>();

        let results = futures::future::join_all(futures).await;
        for r in results {
            assert!(r.is_ok(), "expected Ok, got {:?}", r);
            assert_eq!(r.unwrap().status(), StatusCode::OK);
        }

        // Single-flight: 3 concurrent 401s must trigger exactly one re-auth.
        assert_eq!(
            _mock_reauth.calls_async().await,
            1,
            "expected exactly one re-auth call despite 3 concurrent 401s"
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_service_endpoint_identity() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "test-token", 0, None);
        let base_url = server.base_url();

        let ep = client
            .get_service_endpoint(&ServiceType::Identity, None)
            .await
            .unwrap();
        assert!(ep.url_str().starts_with(&base_url));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_service_endpoint_not_found() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "test-token", 0, None);

        let result = client
            .get_service_endpoint(&ServiceType::Compute, None)
            .await;
        assert!(result.is_err());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_service_endpoint_with_version() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "test-token", 0, None);

        let v3 = ApiVersion::new(3, 0);
        let _ep = client
            .get_service_endpoint(&ServiceType::Identity, Some(&v3))
            .await
            .unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_current_project() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "test-token", 0, None);

        let project = client.get_current_project();
        assert!(project.is_some());
        let project = project.unwrap();
        assert_eq!(project.id.as_deref(), Some("test-project"));
        assert_eq!(project.name.as_deref(), Some("TestProject"));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_auth_token() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "my-secret-token", 0, None);

        let token = client.get_auth_token();
        assert!(token.is_some());
        assert_eq!(token.unwrap().expose_secret(), "my-secret-token");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_auth_state() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "test-token", 0, None);

        let auth_state = client.get_auth_state(None);
        assert!(matches!(auth_state.unwrap(), AuthState::Valid));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_auth_state_with_offset() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "test-token", 0, None);

        // Token expires in 1 hour, offset 2 hours → not valid
        let auth_state = client.get_auth_state(Some(Duration::from_secs(2 * 3600)));
        assert!(!matches!(auth_state.unwrap(), AuthState::Valid));

        // Token expires in 1 hour, offset 30 minutes → valid
        let auth_state = client.get_auth_state(Some(Duration::from_secs(30 * 60)));
        assert!(matches!(auth_state.unwrap(), AuthState::Valid));
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_auth_info() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "test-token", 0, None);

        let auth_info = client.get_auth_info();
        assert!(auth_info.is_some());
        let auth_info = auth_info.unwrap();
        assert!(auth_info.token.project.is_some());
        assert_eq!(
            auth_info.token.project.unwrap().id.as_deref(),
            Some("test-project")
        );
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_401_retry_exhaustion() {
        let server = MockServer::start_async().await;

        // Always 401 for old token
        let mock_401_old = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "old-token");
                then.status(StatusCode::UNAUTHORIZED);
            })
            .await;

        // Re-auth: identity returns new token
        let expires = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)).to_string();
        let _mock_reauth = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::POST).path("/auth/tokens");
                then.status(StatusCode::CREATED)
                    .header("x-subject-token", "new-token")
                    .json_body(json!({
                        "token": {
                            "id": "token-id",
                            "expires_at": &expires,
                            "project": { "id": "test-project", "name": "TestProject" },
                            "user": { "id": "test-user", "name": "test-user" }
                        }
                    }));
            })
            .await;

        // New token also gets 401
        let mock_401_new = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "new-token");
                then.status(StatusCode::UNAUTHORIZED);
            })
            .await;

        let client = create_test_client(&server, "old-token", 1, None);

        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()));

        // Should return 401 after exhausting retries
        let result = client.rest_async(request, Vec::new()).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().status(), StatusCode::UNAUTHORIZED);

        mock_401_old.assert_async().await;
        mock_401_new.assert_async().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_mixed_read_write_concurrency() {
        let server = MockServer::start_async().await;

        let mock = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("X-Auth-Token", "shared-token");
                then.status(StatusCode::OK).body("{\"result\": \"ok\"}");
            })
            .await;

        let client = create_test_client(&server, "shared-token", 0, None);

        let rest_futures: Vec<_> = (0..4)
            .map(|i| {
                let client = client.clone();
                let base_url = server.base_url();
                async move {
                    let request = http::Request::builder()
                        .method(http::Method::GET)
                        .uri(format!("{}/api/test?i={}", base_url, i));
                    client.rest_async(request, Vec::new()).await
                }
            })
            .collect();

        let auth_futures: Vec<_> = (0..4)
            .map(|_| {
                let client = client.clone();
                async move {
                    let _token = client.get_auth_token();
                    Some(client.get_auth_token())
                }
            })
            .collect();

        let rest_results = futures::future::join_all(rest_futures).await;
        for r in rest_results {
            assert!(r.is_ok(), "expected Ok, got {:?}", r);
            assert_eq!(r.unwrap().status(), StatusCode::OK);
        }

        let auth_results = futures::future::join_all(auth_futures).await;
        for r in auth_results {
            assert!(r.is_some());
        }

        mock.assert_calls(4);
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_rest_read_body_async() {
        let server = MockServer::start_async().await;

        let mock = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::POST)
                    .path("/api/upload")
                    .header("X-Auth-Token", "test-token");
                then.status(StatusCode::OK)
                    .body("{\"result\": \"uploaded\"}");
            })
            .await;

        let client = create_test_client(&server, "test-token", 0, None);

        use futures::io::Cursor;
        let body = BoxedAsyncRead::new(Cursor::new(b"{\"data\": \"test\"}".to_vec()));

        let request = http::Request::builder()
            .method(http::Method::POST)
            .uri(format!("{}/api/upload", server.base_url()));

        let result = client.rest_read_body_async(request, body).await;
        assert!(result.is_ok());
        assert_eq!(result.unwrap().status(), StatusCode::OK);

        mock.assert_async().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_download_async() {
        let server = MockServer::start_async().await;

        let mock = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/download")
                    .header("X-Auth-Token", "test-token");
                then.status(StatusCode::OK)
                    .header("content-type", "application/octet-stream")
                    .body("binary-data-here");
            })
            .await;

        let client = create_test_client(&server, "test-token", 0, None);

        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/download", server.base_url()));

        let result = client.download_async(request, Vec::new()).await;
        assert!(result.is_ok());

        let (headers, _stream) = result.unwrap();
        assert!(headers.get("content-type").is_some());

        mock.assert_async().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_download_async_error_status() {
        let server = MockServer::start_async().await;

        server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET).path("/api/download");
                then.status(StatusCode::NOT_FOUND)
                    .json_body(json!({"message": "gone"}));
            })
            .await;

        let client = create_test_client(&server, "test-token", 0, None);

        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/download", server.base_url()));

        let result = client.download_async(request, Vec::new()).await;

        let Err(error) = result else {
            panic!("error status is not reported");
        };
        assert!(error.to_string().contains("404"), "{error}");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_clone_shares_service_endpoint() {
        let server = MockServer::start_async().await;
        let base_url = server.base_url();

        let client = create_test_client(&server, "test-token", 0, None);
        let clone = client.clone();

        // Both should be able to query the identity endpoint
        let ep1 = client
            .get_service_endpoint(&ServiceType::Identity, None)
            .await
            .unwrap();
        let ep2 = clone
            .get_service_endpoint(&ServiceType::Identity, None)
            .await
            .unwrap();

        assert!(ep1.url_str().starts_with(&base_url));
        assert!(ep2.url_str().starts_with(&base_url));
        assert_eq!(ep1.url_str(), ep2.url_str());
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_service_endpoint_refresh_catalog_on_missing() {
        let server = MockServer::start_async().await;

        // Mock the /auth/catalog endpoint that returns a catalog with compute
        let catalog_json = json!({
            "catalog": [
                {
                    "type": "compute",
                    "name": "nova",
                    "endpoints": [
                        {
                            "id": "ep-compute-1",
                            "region_id": "RegionOne",
                            "region": "RegionOne",
                            "interface": "public",
                            "url": "http://nova.example.com/v2.1",
                            "availability_zone_hints": []
                        }
                    ]
                }
            ]
        });

        let _mock_catalog = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET).path("/auth/catalog");
                then.status(StatusCode::OK)
                    .header("content-type", "application/json")
                    .body(catalog_json.to_string());
            })
            .await;

        let client = create_test_client(&server, "test-token", 0, None);

        // Initially compute is not in catalog, but after refresh it should be found
        let ep = client
            .get_service_endpoint(&ServiceType::Compute, None)
            .await
            .unwrap();

        assert_eq!(ep.url_str(), "http://nova.example.com/v2.1");
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_service_endpoint_no_refresh_if_found() {
        let server = MockServer::start_async().await;

        let client = create_test_client(&server, "test-token", 0, None);

        // Identity is in the catalog, so no refresh should happen
        let ep = client
            .get_service_endpoint(&ServiceType::Identity, None)
            .await
            .unwrap();

        assert!(ep.url_str().starts_with(&server.base_url()));
        // No catalog fetch should occur since identity was in initial catalog
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_get_service_endpoint_refresh_failure_returns_error() {
        let server = MockServer::start_async().await;

        // Mock /auth/catalog to return 401 (unauthorized)
        let _mock_catalog = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET).path("/auth/catalog");
                then.status(StatusCode::UNAUTHORIZED)
                    .body(r#"{"Error": "Unauthorized"}"#);
            })
            .await;

        let client = create_test_client(&server, "invalid-token", 0, None);

        // Attempt to get service not in catalog; refresh fails; error returned
        let result = client
            .get_service_endpoint(&ServiceType::Compute, None)
            .await;
        assert!(result.is_err());

        let err = result.unwrap_err();
        match err {
            api::ApiError::Catalog { source } => {
                assert!(matches!(source, CatalogError::ServiceNotConfigured { .. }));
            }
            other => panic!("Expected Catalog::ServiceNotConfigured, got {:?}", other),
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_401_retry_preserves_headers() {
        let server = MockServer::start_async().await;

        let mock_401 = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("x-auth-token", "old-token")
                    .header("content-type", "application/json")
                    .header("x-custom-header", "custom-value");
                then.status(StatusCode::UNAUTHORIZED)
                    .body(r#"{"error": {"message": "Unauthorized"}, "message": "Unauthorized"}"#);
            })
            .await;

        let expires = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)).to_string();
        let _mock_reauth = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::POST).path("/auth/tokens");
                then.status(StatusCode::CREATED)
                    .header("x-subject-token", "new-token")
                    .json_body(json!({
                        "token": {
                            "id": "token-id",
                            "name": "token-name",
                            "expires_at": &expires,
                            "project": {
                                "id": "test-project",
                                "name": "TestProject"
                            },
                            "user": {
                                "id": "test-user",
                                "name": "test-user"
                            }
                        }
                    }));
            })
            .await;

        let mock_200 = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::GET)
                    .path("/api/test")
                    .header("x-auth-token", "new-token")
                    .header("content-type", "application/json")
                    .header("x-custom-header", "custom-value");
                then.status(StatusCode::OK).body("{\"result\": \"ok\"}");
            })
            .await;

        let client = create_test_client(&server, "old-token", 1, None);

        let request = http::Request::builder()
            .method(http::Method::GET)
            .uri(format!("{}/api/test", server.base_url()))
            .header("Content-Type", "application/json")
            .header("X-Custom-Header", "custom-value");

        let result = client.rest_async(request, Vec::new()).await;
        assert!(result.is_ok(), "expected Ok, got {:?}", result);
        assert_eq!(result.as_ref().unwrap().status(), StatusCode::OK);

        mock_401.assert_async().await;
        mock_200.assert_async().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_auto_renew_success() {
        let server = MockServer::start_async().await;

        // Match only on method/path/body-shape ("application_credential"
        // identity method), so this mock exercises the real-credential
        // re-authentication path `enable_auto_renew` must take — not
        // token-exchange (method=`token`), which Keystone pins to the
        // *original* token's expiry and therefore can never actually renew
        // a session (see the doc comment on `enable_auto_renew`).
        let expires = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)).to_string();
        let mock_reauth = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::POST)
                    .path("/auth/tokens")
                    .body_includes("application_credential");
                then.status(StatusCode::CREATED)
                    .header("x-subject-token", "renewed-token")
                    .json_body(json!({
                        "token": {
                            "id": "token-id",
                            "name": "token-name",
                            "expires_at": &expires,
                            "project": {
                                "id": "test-project",
                                "name": "TestProject"
                            },
                            "user": {
                                "id": "test-user",
                                "name": "test-user"
                            }
                        }
                    }));
            })
            .await;

        let mut client = create_test_client(&server, "old-token", 1, None);
        // Renewal must actually replay real credentials (app-cred here),
        // not exchange the still-cached token.
        client.config.auth_type = Some("v3applicationcredential".into());
        if let Some(auth) = &mut client.config.auth {
            auth.application_credential_id = Some("app-cred-id".into());
            auth.application_credential_secret = Some("app-cred-secret".into());
        }
        // Make the token expire almost immediately so the renewal task wakes
        // right away instead of waiting out the 1h default in the fixture.
        {
            let mut guard = client.session_write("test: force near expiry");
            if let Auth::AuthToken(t) = &mut guard.auth
                && let Some(info) = &mut t.auth_info
            {
                info.token.expires_at = openstack_sdk_auth_core::types::TokenTimestamp::now()
                    + std::time::Duration::from_millis(100);
            }
        }
        let generation_before = client.auth_snapshot.load().auth_generation;

        let _handle = client.enable_auto_renew(Duration::from_millis(50));
        tokio::time::sleep(Duration::from_millis(500)).await;

        mock_reauth.assert_async().await;
        let snap = client.auth_snapshot.load();
        assert_eq!(snap.auth_generation, generation_before + 1);
        match &snap.auth {
            Auth::AuthToken(t) => assert_eq!(t.token.expose_secret(), "renewed-token"),
            _ => panic!("expected AuthToken after renewal"),
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_auto_renew_stops_when_client_dropped() {
        let server = MockServer::start_async().await;

        // If the renewal task fires after the client is gone, this mock
        // would be hit; asserting it was never called proves the task
        // stopped instead of renewing against a dropped session.
        let mock_reauth = server
            .mock_async(|when, then| {
                when.method(httpmock::Method::POST).path("/auth/tokens");
                then.status(StatusCode::CREATED)
                    .header("x-subject-token", "renewed-token")
                    .json_body(json!({"token": {}}));
            })
            .await;

        let client = create_test_client(&server, "old-token", 1, None);
        {
            let mut guard = client.session_write("test: force near expiry");
            if let Auth::AuthToken(t) = &mut guard.auth
                && let Some(info) = &mut t.auth_info
            {
                info.token.expires_at = openstack_sdk_auth_core::types::TokenTimestamp::now()
                    + std::time::Duration::from_millis(150);
            }
        }

        let handle = client.enable_auto_renew(Duration::from_millis(50));
        drop(client);
        tokio::time::sleep(Duration::from_millis(400)).await;

        mock_reauth.assert_calls_async(0).await;
        drop(handle);
    }

    // Item 22: `authorize_with_auth_helper`'s cache-lookup step, extracted
    // as `cached_auth_for_scope`, is now a plain sync fn and directly unit
    // testable without any HTTP mocking.
    #[tokio::test]
    async fn test_cached_auth_for_scope_miss_when_nothing_cached() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "old-token", 1, None);
        assert!(
            client
                .cached_auth_for_scope(&AuthTokenScope::Unscoped, false)
                .is_none()
        );
    }

    fn valid_cached_token(secret: &str) -> AuthToken {
        AuthToken {
            token: SecretString::from(secret),
            auth_info: Some(AuthResponse {
                token: openstack_sdk_auth_core::types::TokenInfo {
                    expires_at: openstack_sdk_auth_core::types::TokenTimestamp::now()
                        + std::time::Duration::from_secs(3600),
                    ..Default::default()
                },
            }),
        }
    }

    #[tokio::test]
    async fn test_cached_auth_for_scope_hit() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "old-token", 1, None);
        let cached = valid_cached_token("cached-token");
        {
            let mut session = client.session_write("test: seed cache");
            session
                .state
                .set_scope_auth(&AuthTokenScope::Unscoped, &cached);
        }

        let found = client
            .cached_auth_for_scope(&AuthTokenScope::Unscoped, false)
            .expect("cached auth should be found");
        assert_eq!(found.token.expose_secret(), "cached-token");
    }

    #[tokio::test]
    async fn test_cached_auth_for_scope_ignored_when_renewing() {
        let server = MockServer::start_async().await;
        let client = create_test_client(&server, "old-token", 1, None);
        let cached = valid_cached_token("cached-token");
        {
            let mut session = client.session_write("test: seed cache");
            session
                .state
                .set_scope_auth(&AuthTokenScope::Unscoped, &cached);
        }

        // renew_auth=true must force a fresh login even though a cached
        // token for the scope exists.
        assert!(
            client
                .cached_auth_for_scope(&AuthTokenScope::Unscoped, true)
                .is_none()
        );
    }

    // ------------------------------------------------------------------
    // `load_cacert` tests (issue #2162: custom CA certificate handling).
    // Certificates are generated at runtime with `rcgen`.
    // ------------------------------------------------------------------

    /// Generate a self-signed CA and a leaf certificate signed by it, at
    /// runtime (via `rcgen`). Returns `(ca_pem, leaf_pem, ca_der)`.
    fn gen_ca_and_leaf() -> (String, String, Vec<u8>) {
        use rcgen::{BasicConstraints, CertificateParams, IsCa, Issuer, KeyPair};

        let mut ca_params =
            CertificateParams::new(vec!["test-ca.invalid".to_string()]).expect("valid SAN");
        ca_params.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
        let ca_key = KeyPair::generate().expect("key generation");
        let ca_cert = ca_params.self_signed(&ca_key).expect("self-sign CA");

        let mut leaf_params =
            CertificateParams::new(vec!["test-leaf.invalid".to_string()]).expect("valid SAN");
        leaf_params.is_ca = IsCa::NoCa;
        let leaf_key = KeyPair::generate().expect("key generation");
        let ca_issuer = Issuer::from_params(&ca_params, &ca_key);
        let leaf_cert = leaf_params
            .signed_by(&leaf_key, &ca_issuer)
            .expect("sign leaf with CA");

        (ca_cert.pem(), leaf_cert.pem(), ca_cert.der().to_vec())
    }

    #[test]
    fn load_cacert_accepts_pem_bundle() {
        let (ca_pem, leaf_pem, _ca_der) = gen_ca_and_leaf();
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("ca-bundle.pem");
        fs::write(&path, format!("{ca_pem}{leaf_pem}")).expect("write bundle");

        let certs = load_cacert(&path.to_string_lossy()).expect("PEM bundle should load");
        assert_eq!(
            certs.len(),
            2,
            "both certificates in the bundle should be loaded"
        );
    }

    #[test]
    fn load_cacert_accepts_single_der_certificate() {
        let (_ca_pem, _leaf_pem, ca_der) = gen_ca_and_leaf();
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("ca.der");
        fs::write(&path, &ca_der).expect("write DER");

        let certs = load_cacert(&path.to_string_lossy()).expect("DER certificate should load");
        assert_eq!(
            certs.len(),
            1,
            "the single DER certificate should be loaded"
        );
    }

    #[test]
    fn load_cacert_rejects_empty_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("empty.pem");
        fs::write(&path, b"").expect("write empty file");

        let err = load_cacert(&path.to_string_lossy()).expect_err("empty file must be rejected");
        assert!(
            matches!(err, OpenStackError::CacertNoCertificate { .. }),
            "expected CacertNoCertificate, got {err:?}"
        );
    }

    #[test]
    fn load_cacert_rejects_unparsable_bytes() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("garbage.bin");
        // Neither a PEM bundle nor a valid DER X.509 certificate.
        fs::write(&path, b"this is definitely not a certificate").expect("write garbage");

        let err = load_cacert(&path.to_string_lossy()).expect_err("garbage must be rejected");
        assert!(
            matches!(err, OpenStackError::CacertNoCertificate { .. }),
            "expected CacertNoCertificate, got {err:?}"
        );
    }

    #[test]
    fn load_cacert_missing_file_is_io_error() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("does-not-exist.pem");

        let err = load_cacert(&path.to_string_lossy()).expect_err("missing file must error");
        assert!(
            matches!(err, OpenStackError::IOWithPath { .. }),
            "expected IOWithPath, got {err:?}"
        );
    }

    #[test]
    fn load_cacert_rejects_der_with_trailing_bytes() {
        let (_p, _l, mut ca_der) = gen_ca_and_leaf();
        ca_der.extend_from_slice(b"junk");
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("trailing.der");
        fs::write(&path, &ca_der).expect("write DER");

        let err = load_cacert(&path.to_string_lossy()).expect_err("trailing bytes rejected");
        assert!(
            matches!(err, OpenStackError::CacertNoCertificate { .. }),
            "got {err:?}"
        );
    }

    #[test]
    fn load_cacert_rejects_concatenated_der() {
        let (_p, _l, ca_der) = gen_ca_and_leaf();
        let mut two = ca_der.clone();
        two.extend_from_slice(&ca_der);
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("two.der");
        fs::write(&path, &two).expect("write DER");

        let err = load_cacert(&path.to_string_lossy()).expect_err("concatenated DER rejected");
        assert!(
            matches!(err, OpenStackError::CacertNoCertificate { .. }),
            "got {err:?}"
        );
    }

    #[test]
    fn load_cacert_rejects_pem_without_certificate() {
        let key = rcgen::KeyPair::generate().expect("key generation");
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("key.pem");
        fs::write(&path, key.serialize_pem()).expect("write key");

        let err = load_cacert(&path.to_string_lossy()).expect_err("key-only PEM rejected");
        assert!(
            matches!(err, OpenStackError::CacertNoCertificate { .. }),
            "got {err:?}"
        );
    }

    #[test]
    fn load_cacert_reports_corrupt_pem() {
        let (ca_pem, _l, _d) = gen_ca_and_leaf();
        let broken = ca_pem.replacen("MII", "M!I", 1);
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("broken.pem");
        fs::write(&path, broken).expect("write broken PEM");

        let err = load_cacert(&path.to_string_lossy()).expect_err("corrupt PEM rejected");
        assert!(
            matches!(err, OpenStackError::CacertInvalidPem { .. }),
            "got {err:?}"
        );
    }

    #[test]
    fn load_cacert_certs_accepted_by_client_builder() {
        let (ca_pem, _l, _d) = gen_ca_and_leaf();
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("ca.pem");
        fs::write(&path, ca_pem).expect("write CA");

        let mut builder = reqwest::Client::builder();
        for cert in load_cacert(&path.to_string_lossy()).expect("load") {
            builder = builder.add_root_certificate(cert);
        }
        builder.build().expect("client builds with loaded CA");
    }

    #[test]
    fn load_cacert_expands_tilde() {
        let Some(home) = std::env::var_os("HOME") else {
            return;
        };
        let (ca_pem, _l, _d) = gen_ca_and_leaf();
        let dir = tempfile::tempdir_in(&home).expect("tempdir in HOME");
        fs::write(dir.path().join("ca.pem"), ca_pem).expect("write CA");
        let rel = dir.path().strip_prefix(&home).expect("under HOME");
        let tilde = format!("~/{}/ca.pem", rel.display());

        assert_eq!(load_cacert(&tilde).expect("tilde path loads").len(), 1);
    }
}
