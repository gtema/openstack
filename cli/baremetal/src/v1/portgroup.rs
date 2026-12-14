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

//! Portgroups commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod create_123;
pub mod delete_123;
pub mod list_123;
pub mod patch_123;
pub mod port;
pub mod show_123;

/// Portgroups
///
/// Portgroups bond multiple ports of a node.
#[derive(Parser)]
pub struct PortgroupCommand {
    /// subcommand
    #[command(subcommand)]
    command: PortgroupCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum PortgroupCommands {
    #[command(visible_alias = "create")]
    Create123(Box<create_123::PortgroupCommand>),
    #[command(visible_alias = "delete")]
    Delete123(Box<delete_123::PortgroupCommand>),
    #[command(visible_alias = "list")]
    List123(Box<list_123::PortgroupsCommand>),
    #[command(visible_alias = "patch")]
    Patch123(Box<patch_123::PortgroupCommand>),
    Port(Box<port::PortCommand>),
    #[command(visible_alias = "show")]
    Show123(Box<show_123::PortgroupCommand>),
}

impl PortgroupCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            PortgroupCommands::Create123(cmd) => cmd.take_action(parsed_args, session).await,
            PortgroupCommands::Delete123(cmd) => cmd.take_action(parsed_args, session).await,
            PortgroupCommands::List123(cmd) => cmd.take_action(parsed_args, session).await,
            PortgroupCommands::Patch123(cmd) => cmd.take_action(parsed_args, session).await,
            PortgroupCommands::Port(cmd) => cmd.take_action(parsed_args, session).await,
            PortgroupCommands::Show123(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
