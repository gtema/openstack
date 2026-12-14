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

//! Shared file system `share-instance` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod export_location;
pub mod force_delete;
pub mod list_23;
pub mod os_force_delete;
pub mod os_reset_status;
pub mod reset_status;
pub mod show_23;

/// ShareInstance commands
#[derive(Parser)]
pub struct ShareInstanceCommand {
    #[command(subcommand)]
    command: ShareInstanceCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareInstanceCommands {
    ExportLocation(Box<export_location::ExportLocationCommand>),
    ForceDelete(Box<force_delete::ShareInstanceCommand>),
    #[command(visible_alias = "list")]
    List23(Box<list_23::ShareInstancesCommand>),
    OsForceDelete(Box<os_force_delete::ShareInstanceCommand>),
    OsResetStatus(Box<os_reset_status::ShareInstanceCommand>),
    ResetStatus(Box<reset_status::ShareInstanceCommand>),
    #[command(visible_alias = "show")]
    Show23(Box<show_23::ShareInstanceCommand>),
}

impl ShareInstanceCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareInstanceCommands::ExportLocation(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareInstanceCommands::ForceDelete(cmd) => cmd.take_action(parsed_args, session).await,
            ShareInstanceCommands::List23(cmd) => cmd.take_action(parsed_args, session).await,
            ShareInstanceCommands::OsForceDelete(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareInstanceCommands::OsResetStatus(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareInstanceCommands::ResetStatus(cmd) => cmd.take_action(parsed_args, session).await,
            ShareInstanceCommands::Show23(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
