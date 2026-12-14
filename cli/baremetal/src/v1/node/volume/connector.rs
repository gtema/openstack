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

//! Node volume connectors commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod create_132;
pub mod delete_132;
pub mod list_132;
pub mod patch_132;
pub mod show_132;

/// Node volume connectors
///
/// Volume connectors of a node.
#[derive(Parser)]
pub struct ConnectorCommand {
    /// subcommand
    #[command(subcommand)]
    command: ConnectorCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ConnectorCommands {
    #[command(visible_alias = "create")]
    Create132(Box<create_132::ConnectorCommand>),
    #[command(visible_alias = "delete")]
    Delete132(Box<delete_132::ConnectorCommand>),
    #[command(visible_alias = "list")]
    List132(Box<list_132::ConnectorsCommand>),
    #[command(visible_alias = "patch")]
    Patch132(Box<patch_132::ConnectorCommand>),
    #[command(visible_alias = "show")]
    Show132(Box<show_132::ConnectorCommand>),
}

impl ConnectorCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ConnectorCommands::Create132(cmd) => cmd.take_action(parsed_args, session).await,
            ConnectorCommands::Delete132(cmd) => cmd.take_action(parsed_args, session).await,
            ConnectorCommands::List132(cmd) => cmd.take_action(parsed_args, session).await,
            ConnectorCommands::Patch132(cmd) => cmd.take_action(parsed_args, session).await,
            ConnectorCommands::Show132(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
