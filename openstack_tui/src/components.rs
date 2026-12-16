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

use async_trait::async_trait;
use crossterm::event::{KeyEvent, MouseEvent};
use eyre::Result;
use ratatui::{
    Frame,
    prelude::{Rect, Size},
};
use tokio::sync::mpsc::UnboundedSender;

use crate::{action::Action, config::Config, error::TuiError, mode::Mode, tui::Event};

pub mod auth_helper;
pub mod block_storage;
pub mod cloud_select_popup;
pub mod compute;
pub mod confirm_popup;
pub mod describe;
pub mod dns;
pub mod editor_validation;
pub mod error_popup;
pub mod generic_resource_view;
pub mod header;
pub mod home;
pub mod identity;
pub mod image;
pub mod load_balancer;
pub mod network;
pub mod project_select_popup;
pub mod region_select_popup;
pub mod resource_behaviour;
pub mod resource_select_popup;
pub mod resource_table;
pub mod search_input;
pub mod table_view;
pub mod view_render;
// pub mod modal; // removed – replaced by generic Popup widget
pub use crate::widgets::fuzzy_select::{FuzzySelect, FuzzySelectState};
pub use crate::widgets::popup::Popup;

/// `Component` is a trait that represents a visual and interactive element of the user interface.
/// Implementors of this trait can be registered with the main application loop and will be able to receive events,
/// update state, and be rendered on the screen.
#[async_trait]
pub trait Component {
    /// Return `self` as `&mut dyn Any` so callers can safely downcast to a concrete
    /// component type (e.g. to reuse an existing popup instance).
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;

    /// Register an action handler that can send actions for processing if necessary.
    ///
    /// # Arguments
    ///
    /// * `tx` - An unbounded sender that can send actions.
    ///
    /// # Returns
    ///
    /// * `Result<()>` - An Ok result or an error.
    #[allow(unused_variables)]
    fn register_action_handler(&mut self, _tx: UnboundedSender<Action>) -> Result<(), TuiError> {
        Ok(())
    }
    /// Register a configuration handler that provides configuration settings if necessary.
    ///
    /// # Arguments
    ///
    /// * `config` - Configuration settings.
    ///
    /// # Returns
    ///
    /// * `Result<()>` - An Ok result or an error.
    #[allow(unused_variables)]
    fn register_config_handler(&mut self, _config: Config) -> Result<(), TuiError> {
        Ok(())
    }
    /// Initialize the component with a specified area if necessary.
    ///
    /// # Arguments
    ///
    /// * `area` - Rectangular area to initialize the component within.
    ///
    /// # Returns
    ///
    /// * `Result<()>` - An Ok result or an error.
    fn init(&mut self, _size: Size) -> Result<(), TuiError> {
        Ok(())
    }
    /// Whether the component currently consumes raw text input (e.g. while typing a search
    /// query). While `true` the application does not translate key presses into global or
    /// mode keybinding actions, so characters such as `q` reach the component as typed.
    fn captures_input(&self) -> bool {
        false
    }
    /// API request of the component that is still being fetched (i.e. remaining pages are being
    /// loaded). `Esc` cancels it instead of leaving the view.
    fn pending_request(&self) -> Option<crate::cloud_worker::types::ApiRequest> {
        None
    }
    /// Handle incoming events and produce actions if necessary.
    ///
    /// # Arguments
    ///
    /// * `event` - An optional event to be processed.
    ///
    /// # Returns
    ///
    /// * `Result<Option<Action>>` - An action to be processed or none.
    fn handle_events(&mut self, event: Option<Event>) -> Result<Option<Action>, TuiError> {
        let r = match event {
            Some(Event::Key(key_event)) => self.handle_key_events(key_event)?,
            Some(Event::Mouse(mouse_event)) => self.handle_mouse_events(mouse_event)?,
            _ => None,
        };
        Ok(r)
    }
    /// Handle key events and produce actions if necessary.
    ///
    /// # Arguments
    ///
    /// * `key` - A key event to be processed.
    ///
    /// # Returns
    ///
    /// * `Result<Option<Action>>` - An action to be processed or none.
    #[allow(unused_variables)]
    fn handle_key_events(&mut self, _key: KeyEvent) -> Result<Option<Action>, TuiError> {
        Ok(None)
    }
    /// Handle mouse events and produce actions if necessary.
    ///
    /// # Arguments
    ///
    /// * `mouse` - A mouse event to be processed.
    ///
    /// # Returns
    ///
    /// * `Result<Option<Action>>` - An action to be processed or none.
    #[allow(unused_variables)]
    fn handle_mouse_events(&mut self, _mouse: MouseEvent) -> Result<Option<Action>, TuiError> {
        Ok(None)
    }
    /// Update the state of the component based on a received action. (REQUIRED)
    ///
    /// # Arguments
    ///
    /// * `action` - An action that may modify the state of the component.
    ///
    /// # Returns
    ///
    /// * `Result<Option<Action>>` - An action to be processed or none.
    #[allow(unused_variables)]
    fn update(&mut self, _action: Action, _current_mode: Mode) -> Result<Option<Action>, TuiError> {
        Ok(None)
    }
    /// Render the component on the screen. (REQUIRED)
    ///
    /// # Arguments
    ///
    /// * `f` - A frame used for rendering.
    /// * `area` - The area in which the component should be drawn.
    ///
    /// # Returns
    ///
    /// * `Result<()>` - An Ok result or an error.
    fn draw(&mut self, _f: &mut Frame<'_>, _area: Rect) -> Result<(), TuiError>;
}
