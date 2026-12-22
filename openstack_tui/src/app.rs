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

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use eyre::Result;
use ratatui::prelude::{Rect, *};
use std::collections::{HashMap, VecDeque};
use tokio::sync::{mpsc, oneshot};
use tracing::{debug, error, info, instrument};

use crate::cli::Cli;
use crate::{
    action::Action,
    cloud_worker::{AuthAction, Cloud},
    components::{
        Component, auth_helper::AuthHelper, cloud_select_popup::CloudSelect,
        confirm_popup::ConfirmPopup, describe::Describe, editor_validation,
        error_popup::ErrorPopup, header::Header, home::Home, project_select_popup::ProjectSelect,
        region_select_popup::RegionSelect, resource_select_popup::ApiRequestSelect,
    },
    config::Config,
    error::TuiError,
    mode::Mode,
    tui,
    tui::{Event, Tui},
};

#[derive(Debug, Eq, Hash, PartialEq)]
enum Popup {
    AuthHelper,
    Error,
    SelectApiRequest,
    SwitchCloud,
    SwitchProject,
    SwitchRegion,
    Confirm,
}

/// Whether a newer response for the same request is already waiting in the queue. Listings
/// are delivered as growing snapshots, so only the latest one matters.
fn is_superseded(action: &Action, queued: &VecDeque<Action>) -> bool {
    let Action::ApiResponsesData { request, .. } = action else {
        return false;
    };
    queued.iter().any(
        |later| matches!(later, Action::ApiResponsesData { request: other, .. } if other == request),
    )
}

pub struct App {
    config: Config,
    tick_rate: f64,
    frame_rate: f64,
    components: HashMap<Mode, Box<dyn Component>>,
    header: Box<dyn Component>,
    /// Whether the header is shown (toggled by `ToggleHeader`)
    show_header: bool,
    should_quit: bool,
    should_suspend: bool,
    mode: Mode,
    /// Stack of the mode changes so that <Esc> brings user back in connected modes
    mode_switch_stack: Vec<Mode>,
    action_tx: mpsc::UnboundedSender<Action>,
    action_rx: mpsc::UnboundedReceiver<Action>,
    cloud_worker_tx: mpsc::UnboundedSender<Action>,
    last_tick_key_events: Vec<KeyEvent>,
    cloud_name: Option<String>,
    cloud_connected: bool,
    /// Currently visible popup
    active_popup: Option<Popup>,
    /// Initialized popup components
    popups: HashMap<Popup, Box<dyn Component>>,
}

impl App {
    pub fn new(args: &Cli) -> Result<Self> {
        let config = Config::new()?;
        let mode = Mode::Home;
        let (action_tx, action_rx) = mpsc::unbounded_channel();

        let (cloud_worker, mut cloud_worker_receiver) = mpsc::unbounded_channel();
        let cloud_worker_app_tx = action_tx.clone();
        let client_config = args.os_client_config_file.clone();
        let client_secure_config = args.os_client_secure_file.clone();

        // Single connection (`contexts.yaml`, environment variables) or the selected cloud are
        // resolved here, otherwise the user selects the cloud from the `clouds.yaml`.
        let selector = openstack_sdk::config::selector::ConnectionSelector {
            context: args.os_context.clone(),
            cloud: None,
            from_env: args.cloud_config_from_env,
            env_cloud_name: args.os_cloud_name.clone(),
            project_override: false,
            region_name: None,
            // The TUI lets the user choose from the clouds: no implicit context
            skip_implicit_context: true,
            contexts_file: args.os_context_file.clone(),
            config_file: client_config.clone(),
            secure_file: client_secure_config.clone(),
        };
        let mut context_auth_helper: Option<String> = None;
        let (env_cloud_name, env_cloud_config) =
            if args.os_context.is_some() || args.cloud_config_from_env {
                let resolved = selector.resolve()?;
                for warning in &resolved.warnings {
                    tracing::warn!("{warning}");
                }
                context_auth_helper = resolved.auth_helper;
                (Some(resolved.name), Some(resolved.cloud))
            } else {
                // Cloud names are looked up by the worker when connecting
                (args.os_cloud.clone().or(args.os_cloud_name.clone()), None)
            };

        // Is there a way to initialize HashMap with Box<dyn Foo> as keys in one operation?
        let mut components: HashMap<Mode, Box<dyn Component>> = HashMap::new();
        components.insert(Mode::Home, Box::new(Home::new()));
        components.insert(Mode::Describe, Box::new(Describe::new()));

        // BEGIN GENERATED rust-tui-view app-insert block_storage.backup
        components.insert(
            Mode::Resource(crate::mode::BLOCK_STORAGE_BACKUP),
            Box::new(crate::components::block_storage::backups::BlockStorageBackups::new()),
        );
        // END GENERATED rust-tui-view app-insert block_storage.backup
        // BEGIN GENERATED rust-tui-view app-insert block_storage.snapshot
        components.insert(
            Mode::Resource(crate::mode::BLOCK_STORAGE_SNAPSHOT),
            Box::new(crate::components::block_storage::snapshots::BlockStorageSnapshots::new()),
        );
        // END GENERATED rust-tui-view app-insert block_storage.snapshot
        // BEGIN GENERATED rust-tui-view app-insert block_storage.volume
        components.insert(
            Mode::Resource(crate::mode::BLOCK_STORAGE_VOLUME),
            Box::new(crate::components::block_storage::volumes::BlockStorageVolumes::new()),
        );
        // END GENERATED rust-tui-view app-insert block_storage.volume

        // BEGIN GENERATED rust-tui-view app-insert compute.server
        components.insert(
            Mode::Resource(crate::mode::COMPUTE_SERVER),
            Box::new(crate::components::compute::servers::ComputeServers::new()),
        );
        // END GENERATED rust-tui-view app-insert compute.server
        // BEGIN GENERATED rust-tui-view app-insert compute.server/instance_action
        components.insert(
    Mode::Resource(crate::mode::COMPUTE_SERVER_INSTANCE_ACTION),
    Box::new(crate::components::compute::server_instance_actions::ComputeServerInstanceActions::new()),
);
        // END GENERATED rust-tui-view app-insert compute.server/instance_action
        // BEGIN GENERATED rust-tui-view app-insert compute.server/instance_action/event
        components.insert(
            Mode::Resource(crate::mode::COMPUTE_SERVER_INSTANCE_ACTION_EVENT),
            Box::new(
                crate::components::compute::server_instance_action_events::ComputeServerInstanceActionEvents::new(),
            ),
        );
        // END GENERATED rust-tui-view app-insert compute.server/instance_action/event
        // BEGIN GENERATED rust-tui-view app-insert compute.flavor
        components.insert(
            Mode::Resource(crate::mode::COMPUTE_FLAVOR),
            Box::new(crate::components::compute::flavors::ComputeFlavors::new()),
        );
        // END GENERATED rust-tui-view app-insert compute.flavor
        // BEGIN GENERATED rust-tui-view app-insert compute.aggregate
        components.insert(
            Mode::Resource(crate::mode::COMPUTE_AGGREGATE),
            Box::new(crate::components::compute::aggregates::ComputeAggregates::new()),
        );
        // END GENERATED rust-tui-view app-insert compute.aggregate
        // BEGIN GENERATED rust-tui-view app-insert compute.hypervisor
        components.insert(
            Mode::Resource(crate::mode::COMPUTE_HYPERVISOR),
            Box::new(crate::components::compute::hypervisors::ComputeHypervisors::new()),
        );
        // END GENERATED rust-tui-view app-insert compute.hypervisor

        // BEGIN GENERATED rust-tui-view app-insert dns.recordset
        components.insert(
            Mode::Resource(crate::mode::DNS_RECORDSET),
            Box::new(crate::components::dns::recordsets::DnsRecordsets::new()),
        );
        // END GENERATED rust-tui-view app-insert dns.recordset
        // BEGIN GENERATED rust-tui-view app-insert dns.zone
        components.insert(
            Mode::Resource(crate::mode::DNS_ZONE),
            Box::new(crate::components::dns::zones::DnsZones::new()),
        );
        // END GENERATED rust-tui-view app-insert dns.zone

        // BEGIN GENERATED rust-tui-view app-insert identity.user/application_credential
        components.insert(
    Mode::Resource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
    Box::new(crate::components::identity::application_credentials::IdentityApplicationCredentials::new()),
);
        // END GENERATED rust-tui-view app-insert identity.user/application_credential
        // BEGIN GENERATED rust-tui-view app-insert identity.group
        components.insert(
            Mode::Resource(crate::mode::IDENTITY_GROUP),
            Box::new(crate::components::identity::groups::IdentityGroups::new()),
        );
        // END GENERATED rust-tui-view app-insert identity.group
        // BEGIN GENERATED rust-tui-view app-insert identity.group_user
        components.insert(
            Mode::Resource(crate::mode::IDENTITY_GROUP_USER),
            Box::new(crate::components::identity::group_users::IdentityGroupUsers::new()),
        );
        // END GENERATED rust-tui-view app-insert identity.group_user
        // BEGIN GENERATED rust-tui-view app-insert identity.project
        components.insert(
            Mode::Resource(crate::mode::IDENTITY_PROJECT),
            Box::new(crate::components::identity::projects::IdentityProjects::new()),
        );
        // END GENERATED rust-tui-view app-insert identity.project
        // BEGIN GENERATED rust-tui-view app-insert identity.user
        components.insert(
            Mode::Resource(crate::mode::IDENTITY_USER),
            Box::new(crate::components::identity::users::IdentityUsers::new()),
        );
        // END GENERATED rust-tui-view app-insert identity.user

        // BEGIN GENERATED rust-tui-view app-insert image.image
        components.insert(
            Mode::Resource(crate::mode::IMAGE_IMAGE),
            Box::new(crate::components::image::images::Images::new()),
        );
        // END GENERATED rust-tui-view app-insert image.image

        // BEGIN GENERATED rust-tui-view app-insert load-balancer.loadbalancer
        components.insert(
            Mode::Resource(crate::mode::LB_LOADBALANCER),
            Box::new(crate::components::load_balancer::loadbalancers::LoadBalancers::new()),
        );
        // END GENERATED rust-tui-view app-insert load-balancer.loadbalancer
        // BEGIN GENERATED rust-tui-view app-insert load-balancer.listener
        components.insert(
            Mode::Resource(crate::mode::LB_LISTENER),
            Box::new(crate::components::load_balancer::listeners::LoadBalancerListeners::new()),
        );
        // END GENERATED rust-tui-view app-insert load-balancer.listener
        // BEGIN GENERATED rust-tui-view app-insert load-balancer.pool
        components.insert(
            Mode::Resource(crate::mode::LB_POOL),
            Box::new(crate::components::load_balancer::pools::LoadBalancerPools::new()),
        );
        // END GENERATED rust-tui-view app-insert load-balancer.pool
        // BEGIN GENERATED rust-tui-view app-insert load-balancer.pool/member
        components.insert(
            Mode::Resource(crate::mode::LB_POOL_MEMBER),
            Box::new(
                crate::components::load_balancer::pool_members::LoadBalancerPoolMembers::new(),
            ),
        );
        // END GENERATED rust-tui-view app-insert load-balancer.pool/member
        // BEGIN GENERATED rust-tui-view app-insert load-balancer.healthmonitor
        components.insert(
            Mode::Resource(crate::mode::LB_HEALTHMONITOR),
            Box::new(
                crate::components::load_balancer::health_monitors::LoadBalancerHealthMonitors::new(
                ),
            ),
        );
        // END GENERATED rust-tui-view app-insert load-balancer.healthmonitor

        // BEGIN GENERATED rust-tui-view app-insert network.network
        components.insert(
            Mode::Resource(crate::mode::NETWORK_NETWORK),
            Box::new(crate::components::network::networks::NetworkNetworks::new()),
        );
        // END GENERATED rust-tui-view app-insert network.network
        // BEGIN GENERATED rust-tui-view app-insert network.router
        components.insert(
            Mode::Resource(crate::mode::NETWORK_ROUTER),
            Box::new(crate::components::network::routers::NetworkRouters::new()),
        );
        // END GENERATED rust-tui-view app-insert network.router
        // BEGIN GENERATED rust-tui-view app-insert network.security_group
        components.insert(
            Mode::Resource(crate::mode::NETWORK_SECURITY_GROUP),
            Box::new(crate::components::network::security_groups::NetworkSecurityGroups::new()),
        );
        // END GENERATED rust-tui-view app-insert network.security_group
        // BEGIN GENERATED rust-tui-view app-insert network.security_group_rule
        components.insert(
            Mode::Resource(crate::mode::NETWORK_SECURITY_GROUP_RULE),
            Box::new(
                crate::components::network::security_group_rules::NetworkSecurityGroupRules::new(),
            ),
        );
        // END GENERATED rust-tui-view app-insert network.security_group_rule
        // GENERATED-ANCHOR: component insert
        // BEGIN GENERATED rust-tui-view app-insert identity.domain
        components.insert(
            Mode::Resource(crate::mode::IDENTITY_DOMAIN),
            Box::new(crate::components::identity::domains::IdentityDomains::new()),
        );
        // END GENERATED rust-tui-view app-insert identity.domain
        // BEGIN GENERATED rust-tui-view app-insert network.floatingip_pool
        components.insert(
            Mode::Resource(crate::mode::NETWORK_FLOATINGIP_POOL),
            Box::new(crate::components::network::floatingip_pools::NetworkFloatingipPools::new()),
        );
        // END GENERATED rust-tui-view app-insert network.floatingip_pool
        // BEGIN GENERATED rust-tui-view app-insert network.floatingip
        components.insert(
            Mode::Resource(crate::mode::NETWORK_FLOATINGIP),
            Box::new(crate::components::network::floatingips::NetworkFloatingips::new()),
        );
        // END GENERATED rust-tui-view app-insert network.floatingip
        // BEGIN GENERATED rust-tui-view app-insert network.subnet
        components.insert(
            Mode::Resource(crate::mode::NETWORK_SUBNET),
            Box::new(crate::components::network::subnets::NetworkSubnets::new()),
        );
        // END GENERATED rust-tui-view app-insert network.subnet

        let (auth_helper_control_channel_tx, auth_helper_control_channel_rx) =
            mpsc::channel::<oneshot::Sender<AuthAction>>(10);

        let mut popups: HashMap<Popup, Box<dyn Component>> = HashMap::new();
        popups.insert(Popup::SwitchProject, Box::new(ProjectSelect::new()));
        popups.insert(Popup::SwitchRegion, Box::new(RegionSelect::new()));
        popups.insert(Popup::Error, Box::new(ErrorPopup::new()));
        popups.insert(Popup::SwitchCloud, Box::new(CloudSelect::new()));
        popups.insert(Popup::SelectApiRequest, Box::new(ApiRequestSelect::new()));
        popups.insert(
            Popup::AuthHelper,
            Box::new(AuthHelper::new(auth_helper_control_channel_rx)),
        );

        let auth_helper_control_channel_tx_clone = auth_helper_control_channel_tx.clone();
        let mut cloud = Cloud::new(
            client_config,
            client_secure_config,
            auth_helper_control_channel_tx_clone,
            env_cloud_config,
            context_auth_helper,
        )?;
        tokio::spawn(async move {
            if let Err(err) = cloud
                .run(cloud_worker_app_tx, &mut cloud_worker_receiver)
                .await
            {
                info!("Error in the cloud worker: {}", err);
            }
        });
        Ok(Self {
            tick_rate: args.tick_rate,
            frame_rate: args.frame_rate,
            components,
            header: Box::new(Header::new()),
            show_header: true,
            should_quit: false,
            should_suspend: false,
            config,
            mode,
            mode_switch_stack: Vec::new(),
            action_tx,
            action_rx,
            cloud_worker_tx: cloud_worker,
            last_tick_key_events: Vec::new(),
            cloud_name: env_cloud_name,
            cloud_connected: false,
            active_popup: None,
            popups,
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        let mut tui = tui::Tui::new()?
            .tick_rate(self.tick_rate)
            .frame_rate(self.frame_rate);
        // tui.mouse(true);
        tui.enter()?;

        self.header.register_config_handler(self.config.clone())?;

        for component in self.components.values_mut().chain(self.popups.values_mut()) {
            component.register_action_handler(self.action_tx.clone())?;
        }

        for component in self.components.values_mut().chain(self.popups.values_mut()) {
            component.register_config_handler(self.config.clone())?;
        }

        for component in self.components.values_mut().chain(self.popups.values_mut()) {
            component.init(tui.size()?)?;
        }

        let action_tx = self.action_tx.clone();

        self.cloud_worker_tx.send(Action::ListClouds)?;
        if let Some(cloud_name) = &self.cloud_name {
            action_tx.send(Action::ConnectToCloud(cloud_name.clone()))?;
        }
        action_tx.send(Action::Mode {
            mode: Mode::Home,
            stack: false,
        })?;
        loop {
            let action = self.handle_events(&mut tui).await?;
            self.handle_actions(&mut tui, action)?;

            if self.should_suspend {
                tui.suspend()?;
                action_tx.send(Action::Resume)?;
                action_tx.send(Action::ClearScreen)?;
                // tui.mouse(true);
                tui.enter()?;
            } else if self.should_quit {
                tui.stop()?;
                break;
            }
        }
        tui.exit()?;
        Ok(())
    }

    /// Wait for a terminal event or a queued action, whatever comes first. A received action is
    /// returned to be processed by `handle_actions`.
    async fn handle_events(&mut self, tui: &mut Tui) -> Result<Option<Action>> {
        let event = tokio::select! {
            // Prefer input when both are ready
            biased;
            event = tui.next_event() => event,
            action = self.action_rx.recv() => return Ok(action),
        };
        if let Some(event) = event {
            self.handle_event(event)?;
        }
        Ok(None)
    }

    fn handle_event(&mut self, event: Event) -> Result<()> {
        let action_tx = self.action_tx.clone();
        match event {
            Event::Quit => action_tx.send(Action::Quit)?,
            Event::Tick => action_tx.send(Action::Tick)?,
            Event::Render => action_tx.send(Action::Render)?,
            Event::Resize(x, y) => action_tx.send(Action::Resize(x, y))?,
            Event::Key(key) => self.handle_key_event(key)?,
            _ => {}
        }
        self.dispatch_event(event)
    }

    /// Deliver the event to the popup (if any) or the current component and to the header
    fn dispatch_event(&mut self, event: Event) -> Result<()> {
        let action_tx = self.action_tx.clone();
        if let Some(popup_type) = &self.active_popup {
            if let Some(popup) = self.popups.get_mut(popup_type)
                && let Some(action) = popup.handle_events(Some(event.clone()))?
            {
                action_tx.send(action)?;
            }
        } else if let Some(component) = self.components.get_mut(&self.mode)
            && let Some(action) = component.handle_events(Some(event.clone()))?
        {
            action_tx.send(action)?;
        }
        if let Some(action) = self.header.handle_events(Some(event.clone()))? {
            action_tx.send(action)?;
        }

        Ok(())
    }

    #[instrument(level = "debug", skip(self))]
    fn handle_key_event(&mut self, key: KeyEvent) -> Result<()> {
        debug!("Key event received");
        let action_tx = self.action_tx.clone();
        // The current view is collecting free text (search query): every key except ctrl-c
        // belongs to it and must not trigger keybindings (`q`, `Esc` for the mode stack, ...).
        let input_captured = self.active_popup.is_none()
            && self
                .components
                .get(&self.mode)
                .is_some_and(|component| component.captures_input());
        if input_captured && key != KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL) {
            // Delivered to the component by `handle_events`
        } else if key.code == KeyCode::Esc
            && self.active_popup.is_none()
            && let Some(request) = self
                .components
                .get(&self.mode)
                .and_then(|component| component.pending_request())
        {
            // Esc stops the listing that is still being fetched (the pages loaded so far stay)
            // instead of leaving the view
            action_tx.send(Action::CancelApiRequest(request))?;
        } else if self.active_popup.is_none()
            && let Some(action) = self.config.global_keybindings.get(&vec![key])
        {
            // Normal global keybinding
            action_tx.send(action.action.clone())?;
        } else if key == KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL) {
            action_tx.send(Action::Quit)?;
        } else if key.code == KeyCode::Esc && self.active_popup.is_some() {
            if let Some(popup_type) = &self.active_popup
                && let Some(popup) = self.popups.get_mut(popup_type)
            {
                popup.handle_key_events(key)?;
            }
            // Close the popup
            self.active_popup = None;
            if !self.cloud_connected {
                self.action_tx.send(Action::CloudSelect)?;
            }
        } else if let Some(keymap) = self.config.mode_keybindings.get(&self.mode) {
            // If there is popup open do not try to convert key event to actions (since any
            // keypress may collide with shortcuts of the current mode)
            if self.active_popup.is_none() {
                if let Some(action) = keymap.get(&vec![key]) {
                    action_tx.send(action.action.clone())?;
                } else {
                    // If the key was not handled as a single key action,
                    // then consider it r multi-key combinations.
                    self.last_tick_key_events.push(key);

                    // Check for multi-key combinations
                    if let Some(action) = keymap.get(&self.last_tick_key_events) {
                        self.action_tx.send(action.action.clone())?;
                    } else if key.code == KeyCode::Esc && self.mode_switch_stack.len() > 1 {
                        // remove the current mode from the stack
                        self.mode_switch_stack.pop();
                        if let Some(prev_mode) = self.mode_switch_stack.last() {
                            debug!("Switching to the previous mode {:?}", prev_mode);
                            self.mode = *prev_mode;
                            self.action_tx.send(Action::PrevMode)?;
                        }
                    }
                }
            }
        } else if key.code == KeyCode::Esc && self.mode_switch_stack.len() > 1 {
            // remove the current mode from the stack
            self.mode_switch_stack.pop();
            if let Some(prev_mode) = self.mode_switch_stack.last() {
                debug!("Switching to the previous mode {:?}", prev_mode);
                self.mode = *prev_mode;
                self.action_tx.send(Action::PrevMode)?;
            }
        }
        action_tx.send(Action::Render)?;
        Ok(())
    }

    fn handle_actions(&mut self, tui: &mut Tui, first: Option<Action>) -> Result<()> {
        let mut queue = VecDeque::from_iter(first);
        loop {
            queue.extend(std::iter::from_fn(|| self.action_rx.try_recv().ok()));
            let Some(action) = queue.pop_front() else {
                break;
            };
            // Do not spend time on a listing snapshot which a newer one is going to replace
            if is_superseded(&action, &queue) {
                continue;
            }
            match action {
                Action::Tick => {
                    self.last_tick_key_events.drain(..);
                }
                Action::Quit => {
                    self.should_quit = true;
                    self.cloud_worker_tx.send(Action::Quit)?;
                }
                Action::ToggleHeader => self.show_header = !self.show_header,
                Action::Suspend => self.should_suspend = true,
                Action::Resume => self.should_suspend = false,
                Action::ClearScreen => tui.clear()?,
                Action::Resize(w, h) => self.handle_resize(tui, w, h)?,
                Action::Render => self.render(tui)?,
                Action::Clouds(_)
                    // Started without any cloud selected - switch to CloudSelect mode
                    if self.cloud_name.is_none() => {
                        self.action_tx.send(Action::CloudSelect)?;
                    }

                Action::ConnectedToCloud(_) => {
                    if let Some(popup) = &self.active_popup
                        && (popup == &Popup::SwitchProject || popup == &Popup::SwitchRegion)
                    {
                        // Hide popup
                        self.active_popup = None;
                    }
                    self.cloud_connected = true;
                    self.render(tui)?;
                }
                Action::CloudChangeScope(ref scope) => {
                    if let Some(popup) = &self.active_popup
                        && (popup == &Popup::SwitchProject || popup == &Popup::SwitchRegion)
                    {
                        // Hide popup
                        self.active_popup = None;
                    }
                    self.render(tui)?;
                    self.cloud_worker_tx
                        .send(Action::CloudChangeScope(scope.clone()))?;
                }
                Action::SwitchToRegion(ref region) => {
                    if let Some(popup) = &self.active_popup
                        && popup == &Popup::SwitchRegion
                    {
                        // Hide popup
                        self.active_popup = None;
                    }
                    self.render(tui)?;
                    self.cloud_worker_tx
                        .send(Action::SwitchToRegion(region.clone()))?;
                }
                Action::ApiRequestSelect => {
                    self.active_popup = Some(Popup::SelectApiRequest);
                    self.render(tui)?;
                }
                Action::CloudSelect => {
                    self.active_popup = Some(Popup::SwitchCloud);
                    self.render(tui)?;
                }
                Action::SelectProject => {
                    self.active_popup = Some(Popup::SwitchProject);
                    self.render(tui)?;
                }
                Action::ListClouds => {
                    self.cloud_worker_tx.send(Action::ListClouds)?;
                }
                Action::ListRegions => {
                    self.cloud_worker_tx.send(Action::ListRegions)?;
                }
                Action::SelectRegion => {
                    self.active_popup = Some(Popup::SwitchRegion);
                    self.render(tui)?;
                }
                Action::AuthDataRequired { .. } => {
                    self.active_popup = Some(Popup::AuthHelper);
                    self.render(tui)?;
                }
                Action::Edit {
                    ref template,
                    ref schema,
                    ref original_action,
                } => {
                    tui.exit()?;

                    // When a schema is available, drop it next to the buffer as a temp
                    // file and point editors that understand it (yaml-language-server) at
                    // it via a modeline comment -- completion/live validation for free in
                    // VS Code / neovim+yamlls, harmless elsewhere. Kept alive for the
                    // whole retry loop so the modeline path stays valid across re-edits.
                    let schema_temp_file = schema.as_ref().and_then(|s| {
                        let mut f = tempfile::Builder::new().suffix(".json").tempfile().ok()?;
                        std::io::Write::write_all(&mut f, s.as_bytes()).ok()?;
                        Some(f)
                    });
                    let mut buffer = match &schema_temp_file {
                        Some(f) => format!(
                            "# yaml-language-server: $schema={}\n{template}",
                            f.path().display()
                        ),
                        None => template.clone(),
                    };

                    // Marks the boundary between a (regenerated-every-retry) error banner
                    // and the user's actual content. Without this, each retry appended a
                    // fresh banner on top of `edited`, which already contained the banner
                    // from the previous retry -- stale errors piled up instead of being
                    // replaced. Splitting on this marker lets each retry discard whatever
                    // banner is currently above it before prepending the new one.
                    const CONTENT_MARKER: &str =
                        "# ----- content below this line; messages above are regenerated on every retry, do not edit them -----";
                    let strip_banner = |edited: &str| -> String {
                        match edited.split_once(CONTENT_MARKER) {
                            Some((_, rest)) => rest.trim_start_matches('\n').to_string(),
                            None => edited.to_string(),
                        }
                    };

                    // Retry until the buffer parses as valid YAML and (when a schema is
                    // available) validates against it, or the user abandons the edit --
                    // by clearing the buffer (only comments/whitespace left), quitting the
                    // editor without changing anything (e.g. plain `:q`), or exiting the
                    // editor in a way that produces no usable result (non-zero exit, e.g.
                    // `:cq` or a killed editor process).
                    let parsed = loop {
                        let edited = match edit::edit(&buffer) {
                            Ok(edited) => edited,
                            Err(err) => {
                                tracing::warn!(
                                    "Editor did not return usable content, aborting edit: {err}"
                                );
                                break None;
                            }
                        };
                        tracing::debug!("after editing: '{}'", edited);

                        if edited == buffer {
                            break None;
                        }

                        let content = strip_banner(&edited);
                        let abandoned = content.lines().all(|line| {
                            let trimmed = line.trim();
                            trimmed.is_empty() || trimmed.starts_with('#')
                        });
                        if abandoned {
                            break None;
                        }

                        match yaml_serde::from_str::<serde_json::Value>(&content) {
                            Ok(value) => {
                                // Blank optional fields parse as explicit YAML `null`, but
                                // BODY_SCHEMA property types are rarely declared nullable
                                // (the OpenAPI convention for "optional" is to omit the
                                // key) -- validating/sending them as-is would flag every
                                // blank optional field as a type mismatch.
                                let value = editor_validation::strip_null_fields(value);
                                if let Some(schema_str) = schema {
                                    let errors = editor_validation::validate_body(schema_str, &value);
                                    if !errors.is_empty() {
                                        let comments = errors
                                            .iter()
                                            .map(|e| format!("# {e}"))
                                            .collect::<Vec<_>>()
                                            .join("\n");
                                        buffer = format!(
                                            "# Schema validation failed:\n{comments}\n# Fix the errors below and save to retry, or clear everything below the marker to abort.\n{CONTENT_MARKER}\n{content}"
                                        );
                                        continue;
                                    }
                                }
                                break Some(value);
                            }
                            Err(err) => {
                                buffer = format!(
                                    "# Error parsing YAML: {err}\n# Fix the error below and save to retry, or clear everything below the marker to abort.\n{CONTENT_MARKER}\n{content}"
                                );
                            }
                        }
                    };
                    drop(schema_temp_file);
                    tui.enter()?;
                    // Deferred via Action::ClearScreen (as the suspend/resume path above
                    // does) rather than calling tui.terminal.clear() here directly: that
                    // call reads the cursor position via a DSR terminal query, which can
                    // race with stray output the just-exited $EDITOR left behind and time
                    // out ("cursor position could not be read"). Routing through the
                    // action queue gives the terminal a tick to settle first.
                    self.action_tx.send(Action::ClearScreen)?;
                    if let Some(result) = parsed {
                        self.action_tx.send(Action::EditResult {
                            result,
                            original_action: original_action.clone(),
                        })?;
                    }
                    self.render(tui)?;
                }
                Action::AuthHelperCompleted => {
                    self.active_popup = None;
                    self.render(tui)?;
                }
                Action::Mode { mode, stack }
                    if self.mode != mode => {
                        debug!("Switching from {:?} to {:?}", self.mode, mode);
                        // Hide popup
                        self.active_popup = None;
                        if !stack {
                            self.mode_switch_stack.clear();
                        }
                        self.mode_switch_stack.push(mode);
                        self.mode = mode;
                        self.action_tx.send(Action::Refresh)?;
                        self.render(tui)?;
                    }
                Action::PerformApiRequest(ref request) => {
                    self.cloud_worker_tx
                        .send(Action::PerformApiRequest(request.clone()))?;
                    self.render(tui)?;
                }
                Action::CancelApiRequest(ref request) => {
                    self.cloud_worker_tx
                        .send(Action::CancelApiRequest(request.clone()))?;
                    self.render(tui)?;
                }
                Action::ConnectToCloud(ref cloud) => {
                    self.cloud_worker_tx
                        .send(Action::ConnectToCloud(cloud.clone()))?;
                    self.active_popup = None;
                    self.cloud_connected = false;
                    // Do NOT send Action::Refresh here: the reconnect is async and hasn't
                    // completed yet, so the active view's filter may still be mid-reset
                    // (see GenericResourceView::reset_filter_on_cloud_switch) -- refreshing
                    // now can fire a request with a stale/cleared filter. ConnectedToCloud,
                    // sent once the reconnect actually completes and filters are reseeded,
                    // already triggers the equivalent fetch for the active view.
                    self.render(tui)?;
                }
                Action::Confirm(ref request) => {
                    debug!("Need to confirm {:?}", request);
                    self.active_popup = Some(Popup::Confirm);
                    if let Some(popup) = self.popups.get_mut(&Popup::Confirm) {
                        // ConfirmPopup already exists, reuse by downcasting
                        if let Some(confirm_popup) = popup.as_any_mut().downcast_mut::<ConfirmPopup>() {
                            confirm_popup.update_request(request);
                        }
                    } else {
                        let mut confirm_popup = ConfirmPopup::new(request);
                        confirm_popup.register_action_handler(self.action_tx.clone())?;
                        self.popups.insert(Popup::Confirm, Box::new(confirm_popup));
                    }
                    self.render(tui)?;
                }
                Action::ConfirmRejected(ref _request) => {
                    debug!("Action not confirmed");
                    self.active_popup = None;
                    self.render(tui)?;
                }
                Action::ConfirmAccepted(ref request) => {
                    debug!("Action confirmed");
                    self.cloud_worker_tx
                        .send(Action::PerformApiRequest(request.clone()))?;

                    self.active_popup = None;
                    self.render(tui)?;
                }
                Action::Error { ref action, .. } => {
                    // A failed usage probe (home quota/usage read) is not an
                    // error: the corresponding quota is simply omitted from the
                    // view, so do not pop up.
                    let is_soft = action.as_deref().is_some_and(|a| {
                        matches!(a, Action::PerformApiRequest(r) if r.is_usage_probe())
                    });
                    if !is_soft {
                        self.active_popup = Some(Popup::Error);
                    }
                    self.render(tui)?;
                }
                _ => {}
            }

            // Dispatch to global components
            if let Some(action) = self.header.update(action.clone(), self.mode)? {
                self.action_tx.send(action)?
            };

            // Broadcast to every popup, not just the active one, so a popup that isn't
            // currently shown still sees state-changing actions (e.g. ConnectedToCloud).
            // Invariant: a popup's update() must never unconditionally return an action it
            // (or a peer) will react to the same way again -- this loop's Ok(Some(action))
            // re-enters the action_rx drain below and gets rebroadcast, so a stable echo
            // spins forever. (Hit and fixed once already, in a test stub -- see the
            // RecordingComponent comment in this file's test module.)
            for popup in self.popups.values_mut() {
                match popup.update(action.clone(), self.mode) {
                    Ok(Some(returned_action)) => self.action_tx.send(returned_action)?,
                    Err(err @ TuiError::JsonError { .. }) => {
                        self.action_tx.send(Action::Error {
                            msg: err.to_string(),
                            action: Some(Box::new(action.clone())),
                        })?
                    }
                    _ => {}
                }
            }

            // Broadcast to every mode component, not just the active one, so an inactive
            // view's stored filter/state can stay correct (e.g. ConnectedToCloud seeding
            // a resource's filter before the user ever navigates there).
            // Same re-echo/livelock invariant as the popup loop above applies here too.
            for component in self.components.values_mut() {
                match component.update(action.clone(), self.mode) {
                    Ok(Some(returned_action)) => self.action_tx.send(returned_action)?,
                    Err(err @ TuiError::JsonError { .. }) => {
                        self.action_tx.send(Action::Error {
                            msg: err.to_string(),
                            action: Some(Box::new(action.clone())),
                        })?
                    }
                    _ => {}
                }
            }
            self.render(tui)?;

            // Snapshots may arrive faster than they are applied, so that the queue never
            // gets empty. Read the input in between to stay responsive.
            if matches!(action, Action::ApiResponsesData { .. }) {
                while let Some(event) = tui.try_next_event() {
                    self.handle_event(event)?;
                }
            }
        }
        Ok(())
    }

    #[instrument(level = "trace", skip(self, tui))]
    fn handle_resize(&mut self, tui: &mut Tui, w: u16, h: u16) -> Result<()> {
        tui.resize(Rect::new(0, 0, w, h))?;
        self.render(tui)?;
        Ok(())
    }

    fn render(&mut self, tui: &mut Tui) -> Result<()> {
        tui.draw(|f| {
            let draw_header = self.show_header && f.area().height > 30;
            let rects = Layout::default()
                .constraints(
                    [
                        Constraint::Min(if draw_header { 6 } else { 0 }),
                        Constraint::Percentage(100),
                    ]
                    .as_ref(),
                )
                .split(f.area());
            if draw_header && let Err(e) = self.header.draw(f, rects[0]) {
                self.action_tx
                    .send(Action::Error {
                        msg: format!("Failed to draw: {e:?}"),
                        action: None,
                    })
                    .ok();
            }

            if let Some(component) = self.components.get_mut(&self.mode)
                && let Err(e) = component.draw(f, rects[1])
            {
                error!("Error {:?}", e);
                self.action_tx
                    .send(Action::Error {
                        msg: format!("Failed to draw: {e:?}"),
                        action: None,
                    })
                    .ok();
            }
            if let Some(popup_type) = &self.active_popup
                && let Some(popup) = self.popups.get_mut(popup_type)
                && let Err(e) = popup.draw(f, f.area())
            {
                self.action_tx
                    .send(Action::Error {
                        msg: format!("Failed to draw: {e:?}"),
                        action: None,
                    })
                    .ok();
            }
        })?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::Frame;
    use std::sync::{Arc, Mutex};

    /// Records every action it was updated with, and optionally echoes one action back.
    struct RecordingComponent {
        received: Arc<Mutex<Vec<Action>>>,
        echo: Option<Action>,
    }

    impl RecordingComponent {
        fn new(received: Arc<Mutex<Vec<Action>>>) -> Self {
            Self {
                received,
                echo: None,
            }
        }

        fn with_echo(received: Arc<Mutex<Vec<Action>>>, echo: Action) -> Self {
            Self {
                received,
                echo: Some(echo),
            }
        }
    }

    #[async_trait::async_trait]
    impl Component for RecordingComponent {
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }

        fn update(
            &mut self,
            action: Action,
            _current_mode: Mode,
        ) -> Result<Option<Action>, TuiError> {
            self.received.lock().unwrap().push(action);
            // `.take()`, not `.clone()`: `handle_actions` drains `action_rx` in a `while
            // let Ok(action) = self.action_rx.try_recv()` loop, so a broadcast component
            // that echoed the same action on every call would have its own echo re-enter
            // the queue and be reprocessed forever. Firing the echo exactly once still
            // proves forwarding works, without hanging the test.
            Ok(self.echo.take())
        }

        fn draw(&mut self, _f: &mut Frame<'_>, _area: Rect) -> Result<(), TuiError> {
            Ok(())
        }
    }

    fn make_test_app() -> App {
        let (action_tx, action_rx) = mpsc::unbounded_channel();
        let (cloud_worker_tx, _cloud_worker_rx) = mpsc::unbounded_channel();
        App {
            config: Config::default(),
            tick_rate: 4.0,
            frame_rate: 30.0,
            components: HashMap::new(),
            header: Box::new(crate::components::header::Header::new()),
            show_header: true,
            should_quit: false,
            should_suspend: false,
            mode: Mode::Home,
            mode_switch_stack: Vec::new(),
            action_tx,
            action_rx,
            cloud_worker_tx,
            last_tick_key_events: Vec::new(),
            cloud_name: None,
            cloud_connected: false,
            active_popup: None,
            popups: HashMap::new(),
        }
    }

    /// Like `make_test_app`, but also returns the cloud-worker receiver so a test can
    /// inspect exactly which `Action`s (e.g. `PerformApiRequest`) were sent to the cloud
    /// worker during `handle_actions`.
    fn make_test_app_with_cloud_worker_rx() -> (App, mpsc::UnboundedReceiver<Action>) {
        let (action_tx, action_rx) = mpsc::unbounded_channel();
        let (cloud_worker_tx, cloud_worker_rx) = mpsc::unbounded_channel();
        let app = App {
            config: Config::default(),
            tick_rate: 4.0,
            frame_rate: 30.0,
            components: HashMap::new(),
            header: Box::new(crate::components::header::Header::new()),
            show_header: true,
            should_quit: false,
            should_suspend: false,
            mode: Mode::Home,
            mode_switch_stack: Vec::new(),
            action_tx,
            action_rx,
            cloud_worker_tx,
            last_tick_key_events: Vec::new(),
            cloud_name: None,
            cloud_connected: false,
            active_popup: None,
            popups: HashMap::new(),
        };
        (app, cloud_worker_rx)
    }

    // `Tui::new()` calls `tokio::spawn(async {})` internally, so any test that
    // constructs one needs an active Tokio runtime — use `#[tokio::test]`, not `#[test]`.
    // `openstack_tui`'s dev-dependencies already enable tokio's `rt` + `macros` features
    // (see `openstack_tui/Cargo.toml`), so `#[tokio::test]` is available without changes.

    /// Component stub that reports it is collecting free text input
    struct CapturingComponent(bool, std::sync::Arc<std::sync::Mutex<Vec<KeyEvent>>>);

    #[async_trait::async_trait]
    impl Component for CapturingComponent {
        fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
            self
        }

        fn captures_input(&self) -> bool {
            self.0
        }

        fn handle_key_events(&mut self, key: KeyEvent) -> Result<Option<Action>, TuiError> {
            self.1.lock().unwrap().push(key);
            Ok(None)
        }

        fn draw(&mut self, _f: &mut Frame<'_>, _area: Rect) -> Result<(), TuiError> {
            Ok(())
        }
    }

    fn drain_actions(app: &mut App) -> Vec<Action> {
        std::iter::from_fn(|| app.action_rx.try_recv().ok()).collect()
    }

    #[tokio::test]
    async fn handle_actions_applies_only_latest_listing_snapshot() {
        use crate::cloud_worker::types::{ApiRequest, IdentityUserApiRequest};

        let request = ApiRequest::from(IdentityUserApiRequest::List(Box::default()));
        let snapshot = |len: usize| Action::ApiResponsesData {
            request: request.clone(),
            data: vec![serde_json::Value::Null; len],
            negotiated_version: None,
        };
        let finished = Action::ApiRequestFinished(request.clone());
        let received = Arc::new(Mutex::new(Vec::new()));
        let mut app = make_test_app();
        app.components.insert(
            Mode::Home,
            Box::new(RecordingComponent::new(received.clone())),
        );
        let mut tui = Tui::new_for_test().unwrap();

        for action in [snapshot(50), snapshot(100), snapshot(120), finished.clone()] {
            app.action_tx.send(action).unwrap();
        }
        app.handle_actions(&mut tui, None).unwrap();

        assert_eq!(*received.lock().unwrap(), vec![snapshot(120), finished]);
    }

    #[tokio::test]
    async fn queued_action_wakes_the_loop_without_a_terminal_event() {
        let mut app = make_test_app();
        // Not started, so it never produces an event
        let mut tui = Tui::new_for_test().unwrap();
        app.action_tx.send(Action::Refresh).unwrap();

        let woken = tokio::time::timeout(
            std::time::Duration::from_secs(1),
            app.handle_events(&mut tui),
        )
        .await;

        assert!(woken.is_ok(), "the loop kept waiting for a terminal event");
    }

    #[tokio::test]
    async fn handle_actions_reads_input_between_listing_snapshots() {
        use crate::cloud_worker::types::{ApiRequest, IdentityUserApiRequest};

        let keys = Arc::new(Mutex::new(Vec::new()));
        let mut app = make_test_app();
        app.components
            .insert(Mode::Home, Box::new(CapturingComponent(true, keys.clone())));
        let mut tui = Tui::new_for_test().unwrap();
        let down = KeyEvent::new(KeyCode::Down, KeyModifiers::NONE);
        tui.send_event_for_test(Event::Key(down));
        app.action_tx
            .send(Action::ApiResponsesData {
                request: ApiRequest::from(IdentityUserApiRequest::List(Box::default())),
                data: Vec::new(),
                negotiated_version: None,
            })
            .unwrap();

        app.handle_actions(&mut tui, None).unwrap();

        assert_eq!(*keys.lock().unwrap(), vec![down]);
    }

    #[test]
    fn ctrl_e_toggles_header() {
        let mut app = make_test_app();
        app.config = Config::new().expect("default config must load");
        assert!(app.show_header);

        let key = KeyEvent::new(KeyCode::Char('e'), KeyModifiers::CONTROL);
        app.handle_key_event(key).unwrap();
        assert!(drain_actions(&mut app).contains(&Action::ToggleHeader));
    }

    #[test]
    fn keybindings_are_suspended_while_component_captures_input() {
        let quit = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
        let mut app = make_test_app();
        app.config = Config::new().expect("default config must load");
        app.components.insert(
            Mode::Home,
            Box::new(CapturingComponent(true, Default::default())),
        );

        app.handle_key_event(quit).unwrap();
        assert!(!drain_actions(&mut app).contains(&Action::Quit));

        // ctrl-c still quits
        app.handle_key_event(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL))
            .unwrap();
        assert!(drain_actions(&mut app).contains(&Action::Quit));

        // Without the capture the same key is a regular keybinding
        app.components.insert(
            Mode::Home,
            Box::new(CapturingComponent(false, Default::default())),
        );
        app.handle_key_event(quit).unwrap();
        assert!(drain_actions(&mut app).contains(&Action::Quit));
    }

    #[test]
    fn captured_key_is_delivered_to_the_component() {
        let quit = KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE);
        let received = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let mut app = make_test_app();
        app.config = Config::new().expect("default config must load");
        app.components.insert(
            Mode::Home,
            Box::new(CapturingComponent(true, received.clone())),
        );

        app.handle_key_event(quit).unwrap();
        app.dispatch_event(Event::Key(quit)).unwrap();

        assert_eq!(*received.lock().unwrap(), vec![quit]);
        assert!(!drain_actions(&mut app).contains(&Action::Quit));
    }

    #[tokio::test]
    async fn broadcast_reaches_inactive_mode_component() {
        let mut app = make_test_app();
        let received = Arc::new(Mutex::new(Vec::new()));
        app.components.insert(
            Mode::Resource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
            Box::new(RecordingComponent::new(received.clone())),
        );
        // Active mode is Home, not the resource the stub is registered under.
        app.mode = Mode::Home;

        let token_info = openstack_sdk::types::identity::v3::TokenInfo::default();
        app.action_tx
            .send(Action::ConnectedToCloud(Box::new(token_info)))
            .unwrap();

        let mut tui = crate::tui::Tui::new_for_test().unwrap();
        app.handle_actions(&mut tui, None).unwrap();

        let received = received.lock().unwrap();
        assert!(
            received
                .iter()
                .any(|a| matches!(a, Action::ConnectedToCloud(_))),
            "inactive mode component should still see ConnectedToCloud"
        );
    }

    #[tokio::test]
    async fn broadcast_reaches_inactive_popup() {
        let mut app = make_test_app();
        let received = Arc::new(Mutex::new(Vec::new()));
        app.popups.insert(
            Popup::SwitchRegion,
            Box::new(RecordingComponent::new(received.clone())),
        );
        // No popup is active.
        app.active_popup = None;

        let token_info = openstack_sdk::types::identity::v3::TokenInfo::default();
        app.action_tx
            .send(Action::ConnectedToCloud(Box::new(token_info)))
            .unwrap();

        let mut tui = crate::tui::Tui::new_for_test().unwrap();
        app.handle_actions(&mut tui, None).unwrap();

        let received = received.lock().unwrap();
        assert!(
            received
                .iter()
                .any(|a| matches!(a, Action::ConnectedToCloud(_))),
            "inactive popup should still see ConnectedToCloud"
        );
    }

    #[tokio::test]
    async fn returned_action_from_broadcast_component_is_forwarded() {
        let mut app = make_test_app();
        let received = Arc::new(Mutex::new(Vec::new()));
        app.components.insert(
            Mode::Resource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
            Box::new(RecordingComponent::with_echo(
                received.clone(),
                Action::Refresh,
            )),
        );
        app.mode = Mode::Home;

        app.action_tx.send(Action::Tick).unwrap();

        let mut tui = crate::tui::Tui::new_for_test().unwrap();
        app.handle_actions(&mut tui, None).unwrap();

        // The echoed Action::Refresh should have been forwarded back onto the channel
        // and processed in the same handle_actions call (drains until empty), reaching
        // the same stub component a second time.
        let received = received.lock().unwrap();
        assert!(
            received.iter().any(|a| matches!(a, Action::Refresh)),
            "action returned from update() should be forwarded via action_tx"
        );
    }

    #[tokio::test]
    async fn connected_to_cloud_seeds_application_credentials_filter_when_inactive() {
        use crate::components::identity::application_credentials::IdentityApplicationCredentials;

        let mut app = make_test_app();
        app.components.insert(
            Mode::Resource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
            Box::new(IdentityApplicationCredentials::new()),
        );
        // Active mode is Home -- the application-credentials view is not on screen.
        app.mode = Mode::Home;

        let mut token_info = openstack_sdk::types::identity::v3::TokenInfo::default();
        token_info.user.id = "user-42".to_string();
        app.action_tx
            .send(Action::ConnectedToCloud(Box::new(token_info)))
            .unwrap();

        let mut tui = crate::tui::Tui::new_for_test().unwrap();
        app.handle_actions(&mut tui, None).unwrap();

        let component = app
            .components
            .get_mut(&Mode::Resource(
                crate::mode::IDENTITY_APPLICATION_CREDENTIAL,
            ))
            .unwrap();
        let concrete = component
            .as_any_mut()
            .downcast_mut::<IdentityApplicationCredentials>()
            .unwrap();
        assert_eq!(concrete.filters_for_test().user_id, "user-42");
    }

    #[tokio::test]
    async fn connect_to_cloud_does_not_prematurely_refresh_active_view() {
        // Regression test: ConnectToCloud used to unconditionally send Action::Refresh
        // immediately, before the (async) reconnect completes and before the active
        // view's filter is reseeded by ConnectedToCloud. For a view whose filter gets
        // reset on cloud switch (e.g. application-credentials' user_id), that premature
        // Refresh fired a request with an already-cleared/invalid filter -- e.g. a list
        // request with an empty user_id, which the API rejects with 403.
        use crate::cloud_worker::identity::v3::{
            IdentityApiRequest, IdentityUserApiRequest, IdentityUserApplicationCredentialApiRequest,
        };
        use crate::cloud_worker::types::ApiRequest;
        use crate::components::identity::application_credentials::IdentityApplicationCredentials;

        let (mut app, mut cloud_worker_rx) = make_test_app_with_cloud_worker_rx();
        let mut component = IdentityApplicationCredentials::new();
        // Simulate an already-scoped, properly-populated view (user_id set, data shown).
        let concrete_filter =
            crate::cloud_worker::identity::v3::IdentityUserApplicationCredentialList {
                user_id: "user-42".to_string(),
                ..Default::default()
            };
        let _ = component.update(
            Action::SetIdentityApplicationCredentialListFilters(concrete_filter),
            Mode::Resource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
        );
        app.components.insert(
            Mode::Resource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
            Box::new(component),
        );
        app.mode = Mode::Resource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL);

        app.action_tx
            .send(Action::ConnectToCloud("some-cloud".to_string()))
            .unwrap();

        let mut tui = crate::tui::Tui::new_for_test().unwrap();
        app.handle_actions(&mut tui, None).unwrap();

        // Nothing should have reached the cloud worker with an empty user_id.
        while let Ok(sent) = cloud_worker_rx.try_recv() {
            if let Action::PerformApiRequest(ApiRequest::Identity(IdentityApiRequest::User(boxreq))) =
                &sent
                && let IdentityUserApiRequest::ApplicationCredential(inner) = &**boxreq
                && let IdentityUserApplicationCredentialApiRequest::List(list) = &**inner
            {
                assert!(
                    !list.user_id.is_empty(),
                    "ConnectToCloud must not trigger a premature list request with an \
                     empty/cleared user_id"
                );
            }
        }
    }
}
