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
//! Cloud worker module.
//!
//! Handle communication with the cloud including connection, re-connection (when auth expires) and
//! all the API requests.

use async_trait::async_trait;
use eyre::{Result, eyre};
use openstack_sdk::{
    AsyncOpenStack, MicroVersionStrategy, RenewHandle,
    auth::auth_helper::{AuthHelper, AuthHelperError, ExternalCmd, Fallback},
    config::{CloudConfig, ConfigFile},
};
use secrecy::SecretString;
use std::collections::HashMap;
use std::path::PathBuf;
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use tokio::sync::oneshot;
use tokio::task::AbortHandle;
use tracing::{debug, instrument, trace, warn};

use futures::future::join_all;

use crate::action::Action;

/// Services the TUI needs version-discovered endpoints for.
const TUI_SERVICES: [openstack_sdk::types::ServiceType; 6] = [
    openstack_sdk::types::ServiceType::Compute,
    openstack_sdk::types::ServiceType::BlockStorage,
    openstack_sdk::types::ServiceType::Dns,
    openstack_sdk::types::ServiceType::Image,
    openstack_sdk::types::ServiceType::LoadBalancer,
    openstack_sdk::types::ServiceType::Network,
];

pub mod block_storage;
mod common;
pub mod compute;
pub mod dns;
pub mod identity;
pub mod image;
pub mod load_balancer;
pub mod network;
pub mod types;

pub use crate::cloud_worker::common::CloudWorkerError;

use crate::cloud_worker::types::*;
use crate::error::TuiError;

/// How long before token expiry the background renewal task re-authenticates.
/// The TUI is long-running, so it enables proactive renewal unconditionally
/// instead of checking/renewing per-request.
const AUTO_RENEW_MARGIN: std::time::Duration = std::time::Duration::from_secs(59 * 60);

/// Cloud worker struct
pub(crate) struct Cloud {
    cloud_configs: ConfigFile,
    pub(crate) cloud: Option<AsyncOpenStack>,
    /// Pre-loaded cloud config from environment variables. When set, the
    /// TUI operates in single-cloud mode similar to `--cloud-config-from-env`
    /// in the CLI.
    env_cloud_config: Option<openstack_sdk::config::CloudConfig>,
    /// External command of the `contexts.yaml` user providing the secrets. Takes precedence over
    /// the interactive helper.
    context_auth_helper: Option<String>,
    auth_helper: TuiAuthHelper,
    /// Handle to the background token-renewal task for `cloud`. Dropped
    /// (stopping the task) when replaced by a new connection/scope change,
    /// or when `Cloud` itself is dropped.
    _renew_handle: Option<RenewHandle>,
}

#[derive(Debug)]
pub enum AuthAction {
    Data(String),
    Secret(SecretString),
    Cancel,
}

impl Cloud {
    pub fn new(
        client_config_config_file: Option<PathBuf>,
        client_secure_config_file: Option<PathBuf>,
        auth_helper_control_tx: mpsc::Sender<oneshot::Sender<AuthAction>>,
        env_cloud_config: Option<CloudConfig>,
        context_auth_helper: Option<String>,
    ) -> Result<Self, TuiError> {
        // When running with env-based config the config file is not needed
        // and parsing it may fail for unrelated reasons. Skip the parse in
        // that case so that a broken or missing `clouds.yaml` does not block
        // `--cloud-config-from-env` operation.
        let cfg = if env_cloud_config.is_some() {
            ConfigFile {
                cache: None,
                clouds: None,
                public_clouds: None,
            }
        } else {
            ConfigFile::new_with_user_specified_configs(
                client_config_config_file.as_deref(),
                client_secure_config_file.as_deref(),
            )?
        };

        Ok(Self {
            cloud_configs: cfg,
            cloud: None,
            env_cloud_config,
            context_auth_helper,
            auth_helper: TuiAuthHelper::new(auth_helper_control_tx),
            _renew_handle: None,
        })
    }

    pub async fn connect_to_cloud(&mut self, cloud: String) -> Result<()> {
        debug!("Connecting to cloud {}", cloud);
        let profile = if let Some(ref env_config) = self.env_cloud_config {
            env_config.clone()
        } else {
            self.cloud_configs
                .get_cloud_config(cloud.clone())?
                .ok_or_else(|| eyre!("Cloud `{}` is not present in configuration files", cloud))?
        };
        let auth_helper = self.session_auth_helper();
        let session = AsyncOpenStack::builder(&profile)
            .auth_helper(auth_helper)
            .renew_auth(false)
            .microversion_strategy(MicroVersionStrategy::Ceiling)
            .connect()
            .await?;

        Self::discover_services(&session, &TUI_SERVICES).await;

        // Replacing `self.cloud` also happens here; assigning a new
        // `_renew_handle` first drops (aborts) any renewal task for the
        // previous session.
        self._renew_handle = None;
        self.cloud = Some(session);
        if let Some(cloud) = &self.cloud {
            self._renew_handle = Some(cloud.enable_auto_renew(AUTO_RENEW_MARGIN));
        }

        Ok(())
    }

    /// Concurrently discover version endpoints for the given services.
    async fn discover_services(
        session: &AsyncOpenStack,
        services: &[openstack_sdk::types::ServiceType],
    ) {
        join_all(services.iter().map(|service_type| {
            let session = session.clone();
            async move {
                if let Err(err) = session.discover_service_endpoint(service_type).await {
                    warn!(
                        "Version discovery for the `{}` service failed, continuing with its unversioned catalog endpoint: {}",
                        service_type, err
                    );
                }
            }
        }))
        .await;
    }

    /// Secrets are taken from the helper of the context, what it cannot provide
    /// (i.e. MFA passcode) is asked in the TUI. Neither can do an OAuth2 login.
    fn session_auth_helper(&self) -> Box<dyn AuthHelper> {
        match &self.context_auth_helper {
            Some(helper) => Box::new(Fallback::new(
                ExternalCmd::strict(helper.clone()),
                self.auth_helper.clone(),
            )),
            None => Box::new(self.auth_helper.clone()),
        }
    }

    /// Re-authorise and rediscovers service endpoints for the given session,
    /// sending [`Action::Error`] on re-authorisation failure instead of propagating the error
    /// out of the worker loop. Endpoint discovery is best-effort, see [`Cloud::discover_services`].
    ///
    /// Returns `true` when re-authorisation succeeded, `false` when an [`Action::Error`] was
    /// already emitted.
    async fn prepare_session_for_work(
        session: &mut AsyncOpenStack,
        services: &[openstack_sdk::types::ServiceType],
        app_tx: &UnboundedSender<Action>,
        action: &Action,
    ) -> bool {
        // Re-authorise with current scope so a stale/expired session gets
        // refreshed before we blow up on the first endpoint request.
        if let Err(err) = session.authorize(None, false, true).await {
            let _ = app_tx.send(Action::Error {
                msg: format!("Re-authorisation failed: {err:?}"),
                action: Some(Box::new(action.clone())),
            });
            return false;
        }

        Cloud::discover_services(session, services).await;
        true
    }

    pub async fn switch_auth_scope(
        &mut self,
        scope: &openstack_sdk::auth::authtoken::AuthTokenScope,
        app_tx: &UnboundedSender<Action>,
        action: &Action,
    ) -> bool {
        // Deliberately doesn't touch `_renew_handle`: rescoping goes
        // through token-exchange, which preserves the original token's
        // expiry, so the background task's already-computed sleep target
        // is still correct. It reads live `auth_snapshot` state (shared
        // via the same session `Arc`) on each wakeup and is guarded by
        // `auth_generation`, so it naturally observes the new scope
        // without needing to be respawned.
        let auth_helper = self.session_auth_helper();
        match self.cloud {
            Some(ref mut session) => {
                debug!("Switching connection scope to {:?}", scope);
                // Re-authorise with current scope so a stale/expired session gets
                // refreshed before attempting the scope change.
                if let Err(err) = session.authorize(None, false, true).await {
                    let _ = app_tx.send(Action::Error {
                        msg: format!("Re-authorisation failed: {err:?}"),
                        action: Some(Box::new(action.clone())),
                    });
                    return false;
                }
                if let Err(err) = session
                    .authorize_with_auth_helper(Some(scope.clone()), &auth_helper, false)
                    .await
                {
                    let _ = app_tx.send(Action::Error {
                        msg: format!("Cannot switch session scope: {err:?}"),
                        action: Some(Box::new(action.clone())),
                    });
                    return false;
                }
                debug!("Authed as {:?}", session.get_auth_info());

                Cloud::discover_services(session, &TUI_SERVICES).await;

                if let Some(auth_info) = session.get_auth_info() {
                    let _ = app_tx.send(Action::ConnectedToCloud(Box::new(auth_info.token)));
                }
                true
            }
            _ => {
                let _ = app_tx.send(Action::Error {
                    msg: String::from("Cannot change scope without being connected first"),
                    action: Some(Box::new(action.clone())),
                });
                false
            }
        }
    }

    pub async fn run(
        &mut self,
        app_tx: UnboundedSender<Action>,
        action_rx: &mut UnboundedReceiver<Action>,
    ) -> Result<(), TuiError> {
        self.auth_helper.set_action_tx(app_tx.clone())?;
        // In-flight list requests by `ApiRequest::supersede_key`. Requests run in their own
        // tasks so that a long multi-page listing neither blocks the worker nor delays the
        // request that replaces it (i.e. after the user applied a filter).
        let mut in_flight: HashMap<String, AbortHandle> = HashMap::new();
        while let Some(action) = action_rx.recv().await {
            debug!("Got action {:?}", action);
            // Results of anything started against the previous cloud/region/scope are stale
            if matches!(
                action,
                Action::ConnectToCloud(_) | Action::CloudChangeScope(_) | Action::SwitchToRegion(_)
            ) {
                for (_, handle) in in_flight.drain() {
                    handle.abort();
                }
            }
            match action {
                ref ac @ Action::ConnectToCloud(ref cloud) => {
                    match self.connect_to_cloud(cloud.clone()).await {
                        Ok(()) => {
                            if let Some(cloud) = &self.cloud
                                && let Some(auth_info) = cloud.get_auth_info()
                            {
                                app_tx.send(Action::ConnectedToCloud(Box::new(auth_info.token)))?;
                            }
                            // Re-issue region list now that a new cloud is connected
                            if let Some(ref session) = self.cloud
                                && let Some(regions) = session.get_available_regions()
                            {
                                app_tx.send(Action::Regions(regions))?;
                            }
                        }
                        Err(err) => app_tx.send(Action::Error {
                            msg: format!("Failed to connect to the cloud: {err:?}"),
                            action: Some(Box::new(ac.clone())),
                        })?,
                    }
                }
                Action::ListClouds => {
                    if let Some(ref env_config) = self.env_cloud_config {
                        let cloud_name = env_config
                            .name
                            .clone()
                            .unwrap_or_else(|| String::from("envvars"));
                        app_tx.send(Action::Clouds(vec![cloud_name]))?;
                    } else {
                        app_tx.send(Action::Clouds(self.cloud_configs.get_available_clouds()))?;
                    }
                }
                Action::CloudChangeScope(ref scope) => {
                    let _ = self.switch_auth_scope(scope, &app_tx, &action).await;
                    // Re-issue region list now that the scope has changed
                    if let Some(ref session) = self.cloud
                        && let Some(regions) = session.get_available_regions()
                    {
                        app_tx.send(Action::Regions(regions))?;
                    }
                }
                Action::SwitchToRegion(ref region) => match self.cloud {
                    Some(ref mut session) => {
                        debug!("Switching region to {}", region);
                        if let Err(err) = session.set_region_name(region.clone()) {
                            app_tx.send(Action::Error {
                                msg: format!("Cannot switch region: {err:?}"),
                                action: Some(Box::new(action.clone())),
                            })?;
                        } else if Cloud::prepare_session_for_work(
                            session,
                            &TUI_SERVICES,
                            &app_tx,
                            &action,
                        )
                        .await
                            && let Some(auth_info) = session.get_auth_info()
                        {
                            app_tx.send(Action::ConnectedToCloud(Box::new(auth_info.token)))?;
                        }
                        // Re-issue region list after region switch completes
                        if let Some(ref session) = self.cloud
                            && let Some(regions) = session.get_available_regions()
                        {
                            app_tx.send(Action::Regions(regions))?;
                        }
                    }
                    _ => app_tx.send(Action::Error {
                        msg: String::from("Cannot switch region without being connected first"),
                        action: Some(Box::new(action.clone())),
                    })?,
                },
                Action::ListRegions => {
                    if let Some(ref session) = self.cloud
                        && let Some(regions) = session.get_available_regions()
                    {
                        app_tx.send(Action::Regions(regions))?;
                    }
                }
                ref ac @ Action::PerformApiRequest(ref request) => {
                    if let Some(ref conn) = self.cloud {
                        // No pre-request expiry check needed: the
                        // background task from `enable_auto_renew`
                        // (spawned in `connect_to_cloud`) keeps the token
                        // fresh proactively. If it can't (e.g. interactive
                        // MFA/SSO cloud with no stored credentials),
                        // `rest_async`'s own 401 retry falls back to
                        // `TuiAuthHelper` and prompts the user.
                        in_flight.retain(|_, handle| !handle.is_finished());
                        let key = request.supersede_key();
                        if let Some(key) = &key
                            && let Some(previous) = in_flight.remove(key)
                        {
                            debug!("Cancelling obsolete request {key}");
                            previous.abort();
                        }
                        let mut conn = conn.clone();
                        let request = request.clone();
                        let failed_action = ac.clone();
                        let task_tx = app_tx.clone();
                        let handle = tokio::spawn(async move {
                            if let Err(err) =
                                request.execute_request(&mut conn, &request, &task_tx).await
                            {
                                let _ = task_tx.send(Action::Error {
                                    msg: format!("Error performing API request\n\n{err:?}"),
                                    action: Some(Box::new(failed_action)),
                                });
                            }
                            // Tell the UI that nothing else is coming (also after a failure).
                            // Not reached when the task is aborted, the canceller informs the UI.
                            let _ = task_tx.send(Action::ApiRequestFinished(request));
                        });
                        if let Some(key) = key {
                            in_flight.insert(key, handle.abort_handle());
                        }
                    }
                }
                Action::CancelApiRequest(ref request) => {
                    if let Some(key) = request.supersede_key()
                        && let Some(handle) = in_flight.remove(&key)
                    {
                        debug!("Cancelling request {key}");
                        handle.abort();
                    }
                }
                _ => {}
            };
        }
        Ok(())
    }
}

#[derive(Clone)]
struct TuiAuthHelper {
    app_tx: Option<UnboundedSender<Action>>,
    auth_helper_control_tx: mpsc::Sender<oneshot::Sender<AuthAction>>,
}

impl TuiAuthHelper {
    pub fn new(auth_helper_control_tx: mpsc::Sender<oneshot::Sender<AuthAction>>) -> Self {
        Self {
            app_tx: None,
            auth_helper_control_tx,
        }
    }

    pub fn set_action_tx(&mut self, app_tx: UnboundedSender<Action>) -> Result<(), TuiError> {
        self.app_tx = Some(app_tx);
        Ok(())
    }

    #[instrument(skip(self))]
    async fn initiate(
        &self,
        prompt: String,
        connection_name: Option<String>,
        is_sensitive: bool,
    ) -> Result<oneshot::Receiver<AuthAction>, TuiError> {
        let (sender, receiver) = oneshot::channel();
        self.auth_helper_control_tx.send(sender).await?;
        if let Some(app_tx) = &self.app_tx {
            trace!("Sending request to the app");
            app_tx.send(Action::AuthDataRequired {
                prompt,
                connection_name,
                is_sensitive,
            })?;
        } else {
            return Err(eyre!(
                "Channel between cloud worker and application is missing".to_string(),
            )
            .into());
        }
        Ok(receiver)
    }
}

#[async_trait]
impl AuthHelper for TuiAuthHelper {
    fn clone_box(&self) -> Box<dyn AuthHelper> {
        Box::new(self.clone())
    }

    // The UI cannot show a login URL yet. OAuth2 logins are done with
    // `osc auth login`, the TUI then uses and refreshes those tokens.
    fn is_interactive(&self) -> bool {
        false
    }

    #[instrument(skip(self))]
    async fn get(
        &self,
        prompt: String,
        connection_name: Option<String>,
    ) -> Result<String, AuthHelperError> {
        let receiver = self
            .initiate(prompt, connection_name, true)
            .await
            .map_err(|e| AuthHelperError::Other(e.to_string()))?;
        trace!("Waiting for the auth data to arrive from the UI");
        match receiver.await {
            Ok(AuthAction::Data(dt)) => {
                trace!("auth data received");
                return Ok(dt);
            }
            _ => {
                trace!("auth data request cancelled");
                return Err(AuthHelperError::Other(
                    "error receiving the requested data".to_string(),
                ));
            }
        }
    }

    #[instrument(skip(self))]
    async fn get_secret(
        &self,
        prompt: String,
        connection_name: Option<String>,
    ) -> Result<SecretString, AuthHelperError> {
        let receiver = self
            .initiate(prompt, connection_name, true)
            .await
            .map_err(|e| AuthHelperError::Other(e.to_string()))?;
        trace!("Waiting for the auth data to arrive from the UI");
        match receiver.await {
            Ok(AuthAction::Secret(dt)) => {
                trace!("auth data received");
                Ok(dt)
            }
            _ => {
                trace!("auth data request cancelled");
                return Err(AuthHelperError::Other(
                    "error receiving the requested data".to_string(),
                ));
            }
        }
    }
}

impl ExecuteApiRequest for ApiRequest {
    async fn execute_request(
        &self,
        session: &mut AsyncOpenStack,
        request: &ApiRequest,
        app_tx: &UnboundedSender<Action>,
    ) -> Result<(), CloudWorkerError> {
        match self {
            ApiRequest::BlockStorage(data) => data.execute_request(session, request, app_tx).await,
            ApiRequest::Compute(data) => data.execute_request(session, request, app_tx).await,
            ApiRequest::Dns(data) => data.execute_request(session, request, app_tx).await,
            ApiRequest::Identity(data) => data.execute_request(session, request, app_tx).await,
            ApiRequest::Image(data) => data.execute_request(session, request, app_tx).await,
            ApiRequest::LoadBalancer(data) => data.execute_request(session, request, app_tx).await,
            ApiRequest::Network(data) => data.execute_request(session, request, app_tx).await,
        }
    }
}
