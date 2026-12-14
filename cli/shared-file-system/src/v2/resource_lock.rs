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

//! Shared file system `resource-lock` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create_281;
pub mod delete_281;
pub mod list_281;
pub mod set_281;
pub mod show_281;

/// ResourceLock commands
#[derive(Parser)]
pub struct ResourceLockCommand {
    #[command(subcommand)]
    command: ResourceLockCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ResourceLockCommands {
    #[command(visible_alias = "create")]
    Create281(Box<create_281::ResourceLockCommand>),
    #[command(visible_alias = "delete")]
    Delete281(Box<delete_281::ResourceLockCommand>),
    #[command(visible_alias = "list")]
    List281(Box<list_281::ResourceLocksCommand>),
    #[command(visible_alias = "set")]
    Set281(Box<set_281::ResourceLockCommand>),
    #[command(visible_alias = "show")]
    Show281(Box<show_281::ResourceLockCommand>),
}

impl ResourceLockCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ResourceLockCommands::Create281(cmd) => cmd.take_action(parsed_args, session).await,
            ResourceLockCommands::Delete281(cmd) => cmd.take_action(parsed_args, session).await,
            ResourceLockCommands::List281(cmd) => cmd.take_action(parsed_args, session).await,
            ResourceLockCommands::Set281(cmd) => cmd.take_action(parsed_args, session).await,
            ResourceLockCommands::Show281(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
