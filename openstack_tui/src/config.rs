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
use derive_deref::{Deref, DerefMut};
use eyre::{Result, eyre};
use ratatui::style::{Color, palette::tailwind};
use serde::{
    Deserialize,
    de::{self, Deserializer},
};
use std::fmt;
use std::{
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
};
use thiserror::Error;
use tracing::error;

use crate::{action::Action, mode::Mode};

const CONFIG: &str = include_str!("../.config/config.yaml");

/// Errors which may occur when dealing with OpenStack connection
/// configuration data.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ConfigError {
    #[error("failed to deserialize config: {}", source)]
    Parse {
        /// The source of the error.
        #[from]
        source: config::ConfigError,
    },

    /// Config dir cannot be identified.
    #[error("config dir cannot be identified")]
    ConfigDirCannotBeIdentified,

    /// Config builder error.
    #[error(transparent)]
    ConfigFileBuilder {
        /// The source of the error.
        #[from]
        source: ConfigFileBuilderError,
    },
}

impl ConfigError {
    pub fn parse(source: config::ConfigError) -> Self {
        ConfigError::Parse { source }
    }
}

/// Errors which may occur when adding sources to the [`ConfigFileBuilder`].
#[derive(Error)]
#[non_exhaustive]
pub enum ConfigFileBuilderError {
    /// Config file parsing error.
    #[error("Failed to parse file {path:?}: {source}")]
    FileParse {
        source: Box<config::ConfigError>,
        builder: ConfigFileBuilder,
        path: PathBuf,
    },

    /// Config file deserialization error.
    #[error("Failed to deserialize config {path:?}: {source}")]
    ConfigDeserialize {
        source: Box<config::ConfigError>,
        builder: ConfigFileBuilder,
        path: Option<PathBuf>,
    },

    /// Config file deserialization error.
    #[error("Failed to build config: {source}")]
    ConfigBuild { source: Box<config::ConfigError> },
}

/// A builder to create a [`ConfigFile`] by specifying which files to load.
pub struct ConfigFileBuilder {
    sources: Vec<config::Config>,
}

impl ConfigFileBuilder {
    /// Add a source to the builder. This will directly parse the config and check if it is valid.
    /// Values of sources added first will be overridden by later added sources, if the keys match.
    /// In other words, the sources will be merged, with the later taking precedence over the
    /// earlier ones.
    pub fn add_source(mut self, source: impl AsRef<Path>) -> Result<Self, ConfigFileBuilderError> {
        let config = match config::Config::builder()
            .add_source(config::File::from(source.as_ref()))
            .build()
        {
            Ok(config) => config,
            Err(error) => {
                return Err(ConfigFileBuilderError::FileParse {
                    source: Box::new(error),
                    builder: self,
                    path: source.as_ref().to_owned(),
                });
            }
        };

        if let Err(error) = config.clone().try_deserialize::<Config>() {
            return Err(ConfigFileBuilderError::ConfigDeserialize {
                source: Box::new(error),
                builder: self,
                path: Some(source.as_ref().to_owned()),
            });
        }

        self.sources.push(config);
        Ok(self)
    }

    /// This will build a [`ConfigFile`] with the previously specified sources. Since
    /// the sources have already been checked on errors, this will not fail.
    pub fn build(self) -> Result<Config, ConfigFileBuilderError> {
        let mut config = config::Config::builder();

        for source in self.sources {
            config = config.add_source(source);
        }

        config
            .build()
            .map_err(|err| ConfigFileBuilderError::ConfigBuild {
                source: Box::new(err),
            })?
            .try_deserialize()
            .map_err(|err| ConfigFileBuilderError::ConfigBuild {
                source: Box::new(err),
            })
    }
}

impl fmt::Debug for ConfigFileBuilderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigFileBuilderError::FileParse { source, path, .. } => f
                .debug_struct("FileParse")
                .field("source", source)
                .field("path", path)
                .finish_non_exhaustive(),
            ConfigFileBuilderError::ConfigDeserialize { source, path, .. } => f
                .debug_struct("ConfigDeserialize")
                .field("source", source)
                .field("path", path)
                .finish_non_exhaustive(),
            ConfigFileBuilderError::ConfigBuild { source, .. } => f
                .debug_struct("ConfigBuild")
                .field("source", source)
                .finish_non_exhaustive(),
        }
    }
}

/// TUI config
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Config {
    //#[serde(default, flatten)]
    //pub config: AppConfig,
    #[serde(default)]
    pub mode_keybindings: HashMap<Mode, KeyBindings>,
    #[serde(default)]
    pub global_keybindings: KeyBindings,
    /// Aliases for the mode (for use in the mode selector)
    #[serde(default)]
    pub mode_aliases: BTreeMap<String, Mode>,
    #[serde(default)]
    pub styles: Styles,
    #[serde(default)]
    pub views: HashMap<String, ViewConfig>,
}

/// Output configuration
///
/// This structure is controlling how the table table is being built for a structure.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct ViewConfig {
    /// Limit fields (their titles) to be returned
    #[serde(default)]
    pub default_fields: Vec<String>,
    /// Field (its title) backing row-status coloring, if any
    #[serde(default)]
    pub status_field: Option<String>,
    /// JSON pointer (or "id"/"uuid" fallback if unset) identifying each row, used for
    /// select/delete/describe by id.
    #[serde(default)]
    pub id_field: Option<String>,
    /// Fields configurations
    #[serde(default)]
    pub fields: Vec<FieldConfig>,
}

/// Field output configuration
#[derive(Clone, Debug, Default, Deserialize, Eq, Ord, PartialOrd, PartialEq)]
pub struct FieldConfig {
    /// Attribute name
    pub name: String,
    /// Fixed width of the column
    #[serde(default)]
    pub width: Option<usize>,
    /// Min width of the column
    #[serde(default)]
    pub min_width: Option<usize>,
    /// Max width of the column
    #[serde(default)]
    pub max_width: Option<usize>,
    /// [JSON pointer](https://datatracker.ietf.org/doc/html/rfc6901) to extract data from the
    /// field
    #[serde(default)]
    pub json_pointer: Option<String>,
}

impl Config {
    pub fn new() -> Result<Self, ConfigError> {
        let default_config: config::Config = config::Config::builder()
            .add_source(config::File::from_str(CONFIG, config::FileFormat::Yaml))
            .build()?;

        let config_dir = crate::utils::get_config_dir()
            .ok_or_else(|| ConfigError::ConfigDirCannotBeIdentified)?;
        let mut builder = ConfigFileBuilder {
            sources: Vec::from([default_config]),
        };

        let config_files = [
            ("config.yaml", config::FileFormat::Yaml),
            ("views.yaml", config::FileFormat::Yaml),
        ];
        let mut found_config = false;
        for (file, _format) in &config_files {
            if config_dir.join(file).exists() {
                found_config = true;

                builder = match builder.add_source(config_dir.join(file)) {
                    Ok(builder) => builder,
                    Err(ConfigFileBuilderError::FileParse { source, .. }) => {
                        return Err(ConfigError::parse(*source));
                    }
                    Err(ConfigFileBuilderError::ConfigDeserialize {
                        source,
                        builder,
                        path,
                    }) => {
                        error!(
                            "The file {path:?} could not be deserialized and will be ignored: {source}"
                        );
                        builder
                    }
                    Err(err @ ConfigFileBuilderError::ConfigBuild { .. }) => {
                        return Err(ConfigError::ConfigFileBuilder { source: err });
                    }
                }
            }
        }
        if !found_config {
            tracing::error!("No configuration file found. Application may not behave as expected");
        }

        Ok(builder.build()?)
    }
}

impl ViewConfig {
    pub fn pretty_mode(&self) -> bool {
        true
    }

    pub fn field_data_json_pointer<S: AsRef<str>>(&self, field: S) -> Option<String> {
        self.fields
            .iter()
            .find(|x| x.name.to_lowercase() == field.as_ref().to_lowercase())
            .and_then(|field_config| field_config.json_pointer.clone())
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq, Ord, PartialOrd)]
pub enum CommandType {
    /// ApiRequest action
    #[default]
    ApiRequestAction,
    /// Filter command
    Filter,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Command {
    /// Action
    pub action: Action,
    /// Action description
    pub description: Option<String>,
    /// Type
    #[serde(default)]
    pub r#type: CommandType,
}

#[derive(Clone, Debug, Default, Deref, DerefMut)]
pub struct KeyBindings(pub HashMap<Vec<KeyEvent>, Command>);

#[derive(Clone, Debug, Default, Deref, DerefMut)]
pub struct ModeKeyBindings(pub HashMap<Mode, KeyBindings>);

impl<'de> Deserialize<'de> for KeyBindings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let parsed_map = HashMap::<String, Command>::deserialize(deserializer)?;

        let keybindings: HashMap<Vec<KeyEvent>, Command> = parsed_map
            .into_iter()
            .map(|(key_str, command)| parse_key_sequence(&key_str).map(|km| (km, command)))
            .collect::<Result<HashMap<_, _>>>()
            .map_err(|e| de::Error::custom(e.to_string()))?;

        Ok(KeyBindings(keybindings))
    }
}

fn parse_key_event(raw: &str) -> Result<KeyEvent> {
    let raw_lower = raw.to_ascii_lowercase();
    let (remaining, modifiers) = extract_modifiers(&raw_lower);
    parse_key_code_with_modifiers(remaining, modifiers)
}

fn extract_modifiers(raw: &str) -> (&str, KeyModifiers) {
    let mut modifiers = KeyModifiers::empty();
    let mut current = raw;

    loop {
        match current {
            rest if rest.starts_with("ctrl-") => {
                modifiers.insert(KeyModifiers::CONTROL);
                current = &rest[5..];
            }
            rest if rest.starts_with("alt-") => {
                modifiers.insert(KeyModifiers::ALT);
                current = &rest[4..];
            }
            rest if rest.starts_with("shift-") => {
                modifiers.insert(KeyModifiers::SHIFT);
                current = &rest[6..];
            }
            _ => break, // break out of the loop if no known prefix is detected
        };
    }

    (current, modifiers)
}

fn parse_key_code_with_modifiers(raw: &str, mut modifiers: KeyModifiers) -> Result<KeyEvent> {
    let c = match raw {
        "esc" => KeyCode::Esc,
        "enter" => KeyCode::Enter,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "home" => KeyCode::Home,
        "end" => KeyCode::End,
        "pageup" => KeyCode::PageUp,
        "pagedown" => KeyCode::PageDown,
        "backtab" => {
            modifiers.insert(KeyModifiers::SHIFT);
            KeyCode::BackTab
        }
        "backspace" => KeyCode::Backspace,
        "delete" => KeyCode::Delete,
        "insert" => KeyCode::Insert,
        "f1" => KeyCode::F(1),
        "f2" => KeyCode::F(2),
        "f3" => KeyCode::F(3),
        "f4" => KeyCode::F(4),
        "f5" => KeyCode::F(5),
        "f6" => KeyCode::F(6),
        "f7" => KeyCode::F(7),
        "f8" => KeyCode::F(8),
        "f9" => KeyCode::F(9),
        "f10" => KeyCode::F(10),
        "f11" => KeyCode::F(11),
        "f12" => KeyCode::F(12),
        "space" => KeyCode::Char(' '),
        "hyphen" => KeyCode::Char('-'),
        "minus" => KeyCode::Char('-'),
        "tab" => KeyCode::Tab,
        c if c.len() == 1 => {
            let mut c = c
                .chars()
                .next()
                .ok_or_else(|| eyre!("key_code `{}` should have chars", c))?;
            if modifiers.contains(KeyModifiers::SHIFT) {
                c = c.to_ascii_uppercase();
            }
            KeyCode::Char(c)
        }
        _ => return Err(eyre!("Unable to parse {raw}")),
    };
    Ok(KeyEvent::new(c, modifiers))
}

pub fn key_event_to_string_with_unicode(key_event: &KeyEvent) -> String {
    let char;
    let key_code = match key_event.code {
        KeyCode::Backspace => "⌫",
        KeyCode::Enter => "↵",
        KeyCode::Left => "←",
        KeyCode::Right => "→",
        KeyCode::Up => "↑",
        KeyCode::Down => "↓",
        KeyCode::Home => "home",
        KeyCode::End => "end",
        KeyCode::PageUp => "pageup",
        KeyCode::PageDown => "pagedown",
        KeyCode::Tab => "↹",
        KeyCode::BackTab => "backtab",
        KeyCode::Delete => "⌦",
        KeyCode::Insert => "insert",
        KeyCode::F(c) => {
            char = format!("f({c})");
            &char
        }
        KeyCode::Char(' ') => "⎵",
        KeyCode::Char(c) => {
            char = c.to_string();
            &char
        }
        KeyCode::Esc => "␛",
        KeyCode::Null => "",
        KeyCode::CapsLock => "",
        KeyCode::Menu => "",
        KeyCode::ScrollLock => "",
        KeyCode::Media(_) => "",
        KeyCode::NumLock => "",
        KeyCode::PrintScreen => "",
        KeyCode::Pause => "",
        KeyCode::KeypadBegin => "",
        KeyCode::Modifier(_) => "",
    };

    let mut modifiers = Vec::with_capacity(3);

    if key_event.modifiers.intersects(KeyModifiers::CONTROL) {
        modifiers.push("ctrl");
    }

    if key_event.modifiers.intersects(KeyModifiers::SHIFT) {
        modifiers.push("⇧");
    }

    if key_event.modifiers.intersects(KeyModifiers::ALT) {
        modifiers.push("alt");
    }

    let mut key = modifiers.join("-");

    if !key.is_empty() {
        key.push('-');
    }
    key.push_str(key_code);

    key
}

pub fn key_event_to_string(key_event: &KeyEvent) -> String {
    let char;
    let key_code = match key_event.code {
        KeyCode::Backspace => "backspace",
        KeyCode::Enter => "enter",
        KeyCode::Left => "left",
        KeyCode::Right => "right",
        KeyCode::Up => "up",
        KeyCode::Down => "down",
        KeyCode::Home => "home",
        KeyCode::End => "end",
        KeyCode::PageUp => "pageup",
        KeyCode::PageDown => "pagedown",
        KeyCode::Tab => "tab",
        KeyCode::BackTab => "backtab",
        KeyCode::Delete => "delete",
        KeyCode::Insert => "insert",
        KeyCode::F(c) => {
            char = format!("f({c})");
            &char
        }
        KeyCode::Char(' ') => "space",
        KeyCode::Char(c) => {
            char = c.to_string();
            &char
        }
        KeyCode::Esc => "esc",
        KeyCode::Null => "",
        KeyCode::CapsLock => "",
        KeyCode::Menu => "",
        KeyCode::ScrollLock => "",
        KeyCode::Media(_) => "",
        KeyCode::NumLock => "",
        KeyCode::PrintScreen => "",
        KeyCode::Pause => "",
        KeyCode::KeypadBegin => "",
        KeyCode::Modifier(_) => "",
    };

    let mut modifiers = Vec::with_capacity(3);

    if key_event.modifiers.intersects(KeyModifiers::CONTROL) {
        modifiers.push("ctrl");
    }

    if key_event.modifiers.intersects(KeyModifiers::SHIFT) {
        modifiers.push("shift");
    }

    if key_event.modifiers.intersects(KeyModifiers::ALT) {
        modifiers.push("alt");
    }

    let mut key = modifiers.join("-");

    if !key.is_empty() {
        key.push('-');
    }
    key.push_str(key_code);

    key
}

pub fn parse_key_sequence(raw: &str) -> Result<Vec<KeyEvent>> {
    if raw.chars().filter(|c| *c == '>').count() != raw.chars().filter(|c| *c == '<').count() {
        return Err(eyre!("Unable to parse `{raw}`"));
    }
    let raw = if !raw.contains("><") {
        let raw = raw.strip_prefix('<').unwrap_or(raw);

        raw.strip_prefix('>').unwrap_or(raw)
    } else {
        raw
    };
    let sequences = raw
        .split("><")
        .map(|seq| {
            if let Some(s) = seq.strip_prefix('<') {
                s
            } else if let Some(s) = seq.strip_suffix('>') {
                s
            } else {
                seq
            }
        })
        .collect::<Vec<_>>();

    sequences.into_iter().map(parse_key_event).collect()
}

#[derive(Clone, Debug, Deserialize)]
pub struct Styles {
    pub table: TableColors,
    pub buffer_bg: Color,
    pub fg: Color,
    pub border_fg: Color,
    pub popup_bg: Color,
    pub popup_title_fg: Color,
    pub popup_item_title_fg: Color,
    pub popup_border_fg: Color,
    pub popup_border_error_fg: Color,
    pub popup_border_confirm_fg: Color,
    pub item_fg: Color,
    pub item_selected_bg: Color,
    pub item_highlight_fg: Color,
    pub title_loading_fg: Color,
    pub title_details_fg: Color,
    pub title_filters_fg: Color,
}

impl Default for Styles {
    fn default() -> Self {
        Self {
            table: TableColors::default(),
            buffer_bg: tailwind::SLATE.c950,
            fg: tailwind::WHITE,
            border_fg: tailwind::BLUE.c900,
            popup_bg: tailwind::BLUE.c900,
            popup_title_fg: tailwind::BLUE.c400,
            popup_item_title_fg: tailwind::SLATE.c200,
            popup_border_fg: tailwind::WHITE,
            popup_border_error_fg: tailwind::RED.c600,
            popup_border_confirm_fg: tailwind::BLUE.c600,
            item_selected_bg: tailwind::BLUE.c400,
            item_fg: tailwind::SLATE.c200,
            item_highlight_fg: tailwind::RED.c950,
            title_loading_fg: tailwind::PINK.c400,
            title_details_fg: tailwind::BLUE.c400,
            title_filters_fg: tailwind::VIOLET.c400,
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct TableColors {
    pub buffer_bg: Color,
    pub header_bg: Color,
    pub header_fg: Color,
    pub row_fg: Color,
    pub row_fg_error: Color,
    pub row_fg_processing: Color,
    pub row_fg_inactive: Color,
    pub row_fg_selected: Color,
    pub row_bg_normal: Color,
    pub row_bg_alt: Color,
    pub footer_border: Color,
}

impl Default for TableColors {
    fn default() -> Self {
        Self {
            buffer_bg: tailwind::SLATE.c950,
            header_bg: tailwind::BLUE.c900,
            header_fg: tailwind::SLATE.c200,
            row_fg: tailwind::SLATE.c200,
            row_fg_error: tailwind::RED.c600,
            row_fg_processing: tailwind::FUCHSIA.c500,
            row_fg_inactive: tailwind::CYAN.c300,
            row_fg_selected: tailwind::BLUE.c400,
            row_bg_normal: tailwind::SLATE.c950,
            row_bg_alt: tailwind::SLATE.c900,
            footer_border: tailwind::BLUE.c400,
        }
    }
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn test_simple_keys() {
        assert_eq!(
            parse_key_event("a").unwrap(),
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::empty())
        );

        assert_eq!(
            parse_key_event("enter").unwrap(),
            KeyEvent::new(KeyCode::Enter, KeyModifiers::empty())
        );

        assert_eq!(
            parse_key_event("esc").unwrap(),
            KeyEvent::new(KeyCode::Esc, KeyModifiers::empty())
        );
    }

    #[test]
    fn test_with_modifiers() {
        assert_eq!(
            parse_key_event("ctrl-a").unwrap(),
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL)
        );

        assert_eq!(
            parse_key_event("alt-enter").unwrap(),
            KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT)
        );

        assert_eq!(
            parse_key_event("shift-esc").unwrap(),
            KeyEvent::new(KeyCode::Esc, KeyModifiers::SHIFT)
        );
    }

    #[test]
    fn test_multiple_modifiers() {
        assert_eq!(
            parse_key_event("ctrl-alt-a").unwrap(),
            KeyEvent::new(
                KeyCode::Char('a'),
                KeyModifiers::CONTROL | KeyModifiers::ALT
            )
        );

        assert_eq!(
            parse_key_event("ctrl-shift-enter").unwrap(),
            KeyEvent::new(KeyCode::Enter, KeyModifiers::CONTROL | KeyModifiers::SHIFT)
        );
    }

    #[test]
    fn test_reverse_multiple_modifiers() {
        assert_eq!(
            key_event_to_string(&KeyEvent::new(
                KeyCode::Char('a'),
                KeyModifiers::CONTROL | KeyModifiers::ALT
            )),
            "ctrl-alt-a".to_string()
        );
    }

    #[test]
    fn test_invalid_keys() {
        assert!(parse_key_event("invalid-key").is_err());
        assert!(parse_key_event("ctrl-invalid-key").is_err());
    }

    #[test]
    fn test_case_insensitivity() {
        assert_eq!(
            parse_key_event("CTRL-a").unwrap(),
            KeyEvent::new(KeyCode::Char('a'), KeyModifiers::CONTROL)
        );

        assert_eq!(
            parse_key_event("AlT-eNtEr").unwrap(),
            KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT)
        );
    }

    #[test]
    fn default_config_yaml_loads_and_has_migrated_security_group_keybindings() {
        let config = Config::new().expect("default config.yaml must load");
        let rule_mode = Mode::Resource(crate::mode::NETWORK_SECURITY_GROUP_RULE);
        let bindings = config
            .mode_keybindings
            .get(&rule_mode)
            .expect("Resource(network.security_group_rule) keybindings must be present");
        assert!(
            bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ResourceOp {
                    key,
                    op: crate::action::ResourceOp::Delete,
                } if key == crate::mode::NETWORK_SECURITY_GROUP_RULE
            )),
            "expected a ResourceOp{{key, op: Delete}} binding for the security group rule view"
        );
    }

    #[test]
    fn default_config_yaml_loads_and_has_migrated_network_keybindings() {
        let config = Config::new().expect("default config.yaml must load");
        let network_mode = Mode::Resource(crate::mode::NETWORK_NETWORK);
        let bindings = config
            .mode_keybindings
            .get(&network_mode)
            .expect("Resource(network.network) keybindings must be present");
        assert!(
            bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::NETWORK_SUBNET
            )),
            "expected a ShowResource(network.subnet) binding for the network view"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::NETWORK_ROUTER)),
            "Resource(network.router) keybindings must be present"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::NETWORK_SUBNET)),
            "Resource(network.subnet) keybindings must be present"
        );
    }

    #[test]
    fn default_config_yaml_has_floating_ip_and_external_network_bindings() {
        let config = Config::new().expect("default config.yaml must load");
        let bindings = config
            .mode_keybindings
            .get(&Mode::Resource(crate::mode::NETWORK_NETWORK))
            .expect("Resource(network.network) keybindings must be present");
        assert!(bindings.0.values().any(|cmd| matches!(
            &cmd.action,
            Action::SetNetworkNetworkListFilters(f) if f.router_external == Some(true)
        )));
        for network_type in ["flat", "vlan", "geneve"] {
            assert!(
                bindings.0.values().any(|cmd| matches!(
                    &cmd.action,
                    Action::SetNetworkNetworkListFilters(f)
                    if f.provider_network_type.as_deref() == Some(network_type)
                )),
                "network view must filter by the {network_type} network type"
            );
        }
        for key in [
            crate::mode::NETWORK_FLOATINGIP,
            crate::mode::NETWORK_FLOATINGIP_POOL,
        ] {
            assert!(
                bindings
                    .0
                    .values()
                    .any(|cmd| matches!(cmd.action, Action::ShowResource(k) if k == key)),
                "network view must navigate to {key}"
            );
            assert!(
                config.mode_keybindings.contains_key(&Mode::Resource(key)),
                "{key} keybindings must be present"
            );
        }
    }

    #[test]
    fn default_config_yaml_loads_and_has_migrated_block_storage_keybindings() {
        let config = Config::new().expect("default config.yaml must load");
        let volume_mode = Mode::Resource(crate::mode::BLOCK_STORAGE_VOLUME);
        let bindings = config
            .mode_keybindings
            .get(&volume_mode)
            .expect("Resource(block_storage.volume) keybindings must be present");
        assert!(
            bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ResourceOp { key, op: crate::action::ResourceOp::Delete }
                if key == crate::mode::BLOCK_STORAGE_VOLUME
            )),
            "expected a ResourceOp{{key, op: Delete}} binding for the block_storage.volume view"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::BLOCK_STORAGE_BACKUP)),
            "Resource(block_storage.backup) keybindings must be present"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::BLOCK_STORAGE_SNAPSHOT)),
            "Resource(block_storage.snapshot) keybindings must be present"
        );
    }

    #[test]
    fn default_config_yaml_loads_and_has_migrated_dns_keybindings() {
        let config = Config::new().expect("default config.yaml must load");
        let zone_mode = Mode::Resource(crate::mode::DNS_ZONE);
        let bindings = config
            .mode_keybindings
            .get(&zone_mode)
            .expect("Resource(dns.zone) keybindings must be present");
        assert!(
            bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ResourceOp { key, op: crate::action::ResourceOp::Delete }
                if key == crate::mode::DNS_ZONE
            )),
            "expected a ResourceOp{{key, op: Delete}} binding for the dns.zone view"
        );
        assert!(
            bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::DNS_RECORDSET
            )),
            "expected a ShowResource(dns.recordset) binding for the dns.zone view"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::DNS_RECORDSET)),
            "Resource(dns.recordset) keybindings must be present"
        );
    }

    #[test]
    fn default_config_yaml_loads_and_has_migrated_image_keybindings() {
        let config = Config::new().expect("default config.yaml must load");
        let image_mode = Mode::Resource(crate::mode::IMAGE_IMAGE);
        let bindings = config
            .mode_keybindings
            .get(&image_mode)
            .expect("Resource(image.image) keybindings must be present");
        assert!(
            bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ResourceOp { key, op: crate::action::ResourceOp::Delete }
                if key == crate::mode::IMAGE_IMAGE
            )),
            "expected a ResourceOp{{key, op: Delete}} binding for the image.image view"
        );
    }

    #[test]
    fn default_config_yaml_loads_and_has_migrated_compute_keybindings() {
        let config = Config::new().expect("default config.yaml must load");
        let server_mode = Mode::Resource(crate::mode::COMPUTE_SERVER);
        let bindings = config
            .mode_keybindings
            .get(&server_mode)
            .expect("Resource(compute.server) keybindings must be present");
        assert!(
            bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ResourceOp { key, op: crate::action::ResourceOp::Delete }
                if key == crate::mode::COMPUTE_SERVER
            )),
            "expected a ResourceOp{{key, op: Delete}} binding for the compute.server view"
        );
        assert!(
            bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::COMPUTE_SERVER_INSTANCE_ACTION
            )),
            "expected a ShowResource(compute.server/instance_action) binding for the compute.server view"
        );
        let flavor_mode = Mode::Resource(crate::mode::COMPUTE_FLAVOR);
        let flavor_bindings = config
            .mode_keybindings
            .get(&flavor_mode)
            .expect("Resource(compute.flavor) keybindings must be present");
        assert!(
            flavor_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::COMPUTE_SERVER
            )),
            "expected a ShowResource(compute.server) binding for the compute.flavor view"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::COMPUTE_SERVER_INSTANCE_ACTION)),
            "Resource(compute.server/instance_action) keybindings must be present"
        );
    }

    #[test]
    fn default_config_yaml_binds_identity_enable_disable() {
        let config = Config::new().expect("default config must load");
        for (key, action) in [
            (
                crate::mode::IDENTITY_PROJECT,
                Action::IdentityProjectOp {
                    key: crate::mode::IDENTITY_PROJECT,
                    op: crate::action::IdentityProjectOp::FlipEnable,
                },
            ),
            (
                crate::mode::IDENTITY_DOMAIN,
                Action::IdentityDomainOp {
                    key: crate::mode::IDENTITY_DOMAIN,
                    op: crate::action::IdentityDomainOp::FlipEnable,
                },
            ),
        ] {
            let bindings = config
                .mode_keybindings
                .get(&Mode::Resource(key))
                .expect("keybindings must be present");
            assert!(bindings.0.values().any(|cmd| cmd.action == action));
        }
    }

    #[test]
    fn default_config_yaml_loads_and_has_migrated_identity_keybindings() {
        let config = Config::new().expect("default config.yaml must load");
        let group_mode = Mode::Resource(crate::mode::IDENTITY_GROUP);
        let group_bindings = config
            .mode_keybindings
            .get(&group_mode)
            .expect("Resource(identity.group) keybindings must be present");
        assert!(
            group_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ResourceOp { key, op: crate::action::ResourceOp::Delete }
                if key == crate::mode::IDENTITY_GROUP
            )),
            "expected a ResourceOp{{key, op: Delete}} binding for the identity.group view"
        );
        assert!(
            group_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::IDENTITY_GROUP_USER
            )),
            "expected a ShowResource(identity.group_user) binding for the identity.group view"
        );
        let user_mode = Mode::Resource(crate::mode::IDENTITY_USER);
        let user_bindings = config
            .mode_keybindings
            .get(&user_mode)
            .expect("Resource(identity.user) keybindings must be present");
        assert!(
            user_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::IdentityUserOp { key, op: crate::action::IdentityUserOp::Delete }
                if key == crate::mode::IDENTITY_USER
            )),
            "expected an IdentityUserOp{{key, op: Delete}} binding for the identity.user view"
        );
        assert!(
            user_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::IdentityUserOp { key, op: crate::action::IdentityUserOp::FlipEnable }
                if key == crate::mode::IDENTITY_USER
            )),
            "expected an IdentityUserOp{{key, op: FlipEnable}} binding for the identity.user view"
        );
        assert!(
            user_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::IDENTITY_APPLICATION_CREDENTIAL
            )),
            "expected a ShowResource(identity.user/application_credential) binding for the identity.user view"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::IDENTITY_GROUP_USER)),
            "Resource(identity.group_user) keybindings must be present"
        );
        assert!(
            config.mode_keybindings.contains_key(&Mode::Resource(
                crate::mode::IDENTITY_APPLICATION_CREDENTIAL
            )),
            "Resource(identity.user/application_credential) keybindings must be present"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::IDENTITY_PROJECT)),
            "Resource(identity.project) keybindings must be present"
        );
    }

    #[test]
    fn default_config_yaml_loads_and_has_migrated_loadbalancer_keybindings() {
        let config = Config::new().expect("default config.yaml must load");
        let lb_mode = Mode::Resource(crate::mode::LB_LOADBALANCER);
        let lb_bindings = config
            .mode_keybindings
            .get(&lb_mode)
            .expect("Resource(load-balancer.loadbalancer) keybindings must be present");
        assert!(
            lb_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::LB_LISTENER
            )),
            "expected a ShowResource(load-balancer.listener) binding for the loadbalancer view"
        );
        assert!(
            lb_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::LB_POOL
            )),
            "expected a ShowResource(load-balancer.pool) binding for the loadbalancer view"
        );
        let pool_mode = Mode::Resource(crate::mode::LB_POOL);
        let pool_bindings = config
            .mode_keybindings
            .get(&pool_mode)
            .expect("Resource(load-balancer.pool) keybindings must be present");
        assert!(
            pool_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::LB_POOL_MEMBER
            )),
            "expected a ShowResource(load-balancer.pool/member) binding for the pool view"
        );
        assert!(
            pool_bindings.0.values().any(|cmd| matches!(
                cmd.action,
                Action::ShowResource(key) if key == crate::mode::LB_HEALTHMONITOR
            )),
            "expected a ShowResource(load-balancer.healthmonitor) binding for the pool view"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::LB_LISTENER)),
            "Resource(load-balancer.listener) keybindings must be present"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::LB_POOL_MEMBER)),
            "Resource(load-balancer.pool/member) keybindings must be present"
        );
        assert!(
            config
                .mode_keybindings
                .contains_key(&Mode::Resource(crate::mode::LB_HEALTHMONITOR)),
            "Resource(load-balancer.healthmonitor) keybindings must be present"
        );
    }

    #[test]
    fn view_config_has_no_wide_fields_or_wide() {
        let cfg = ViewConfig {
            default_fields: vec!["id".into()],
            status_field: None,
            id_field: Some("uuid".into()),
            fields: vec![],
        };
        assert_eq!(cfg.default_fields, vec!["id".to_string()]);
        assert_eq!(cfg.id_field, Some("uuid".to_string()));
    }

    #[test]
    fn pretty_mode_is_always_true() {
        let cfg = ViewConfig::default();
        assert!(cfg.pretty_mode());
    }

    #[test]
    fn field_data_json_pointer_returns_configured_override() {
        let cfg = ViewConfig {
            fields: vec![FieldConfig {
                name: "flavor".into(),
                json_pointer: Some("/original_name".into()),
                ..Default::default()
            }],
            ..Default::default()
        };
        assert_eq!(
            cfg.field_data_json_pointer("Flavor"),
            Some("/original_name".to_string())
        );
        assert_eq!(cfg.field_data_json_pointer("missing"), None);
    }
}
