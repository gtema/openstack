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

//! Volume targets commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod connector;
pub mod create_132;
pub mod delete_132;
pub mod get_132;
pub mod list_132;
pub mod patch_132;
pub mod show_132;

/// Volume targets
///
/// Volume targets and the volume resource links.
#[derive(Parser)]
pub struct VolumeCommand {
    /// subcommand
    #[command(subcommand)]
    command: VolumeCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum VolumeCommands {
    Connector(Box<connector::ConnectorCommand>),
    #[command(visible_alias = "create")]
    Create132(Box<create_132::VolumeCommand>),
    #[command(visible_alias = "delete")]
    Delete132(Box<delete_132::VolumeCommand>),
    #[command(visible_alias = "get")]
    Get132(Box<get_132::VolumeCommand>),
    #[command(visible_alias = "list")]
    List132(Box<list_132::VolumesCommand>),
    #[command(visible_alias = "patch")]
    Patch132(Box<patch_132::VolumeCommand>),
    #[command(visible_alias = "show")]
    Show132(Box<show_132::VolumeCommand>),
}

impl VolumeCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            VolumeCommands::Connector(cmd) => cmd.take_action(parsed_args, session).await,
            VolumeCommands::Create132(cmd) => cmd.take_action(parsed_args, session).await,
            VolumeCommands::Delete132(cmd) => cmd.take_action(parsed_args, session).await,
            VolumeCommands::Get132(cmd) => cmd.take_action(parsed_args, session).await,
            VolumeCommands::List132(cmd) => cmd.take_action(parsed_args, session).await,
            VolumeCommands::Patch132(cmd) => cmd.take_action(parsed_args, session).await,
            VolumeCommands::Show132(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
