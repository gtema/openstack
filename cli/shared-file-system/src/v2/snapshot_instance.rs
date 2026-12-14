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

//! Shared file system `snapshot-instance` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod export_location;
pub mod list_219;
pub mod reset_status;
pub mod show_219;

/// SnapshotInstance commands
#[derive(Parser)]
pub struct SnapshotInstanceCommand {
    #[command(subcommand)]
    command: SnapshotInstanceCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum SnapshotInstanceCommands {
    ExportLocation(Box<export_location::ExportLocationCommand>),
    #[command(visible_alias = "list")]
    List219(Box<list_219::SnapshotInstancesCommand>),
    ResetStatus(Box<reset_status::SnapshotInstanceCommand>),
    #[command(visible_alias = "show")]
    Show219(Box<show_219::SnapshotInstanceCommand>),
}

impl SnapshotInstanceCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            SnapshotInstanceCommands::ExportLocation(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SnapshotInstanceCommands::List219(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotInstanceCommands::ResetStatus(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SnapshotInstanceCommands::Show219(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
