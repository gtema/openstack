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

//! Shared file system `share-replica` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create_211;
pub mod delete_211;
pub mod export_location;
pub mod force_delete;
pub mod list_211;
pub mod promote;
pub mod reset_replica_state;
pub mod reset_status;
pub mod resync;
pub mod show_211;

/// ShareReplica commands
#[derive(Parser)]
pub struct ShareReplicaCommand {
    #[command(subcommand)]
    command: ShareReplicaCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareReplicaCommands {
    #[command(visible_alias = "create")]
    Create211(Box<create_211::ShareReplicaCommand>),
    #[command(visible_alias = "delete")]
    Delete211(Box<delete_211::ShareReplicaCommand>),
    ExportLocation(Box<export_location::ExportLocationCommand>),
    ForceDelete(Box<force_delete::ShareReplicaCommand>),
    #[command(visible_alias = "list")]
    List211(Box<list_211::ShareReplicasCommand>),
    Promote(Box<promote::ShareReplicaCommand>),
    ResetReplicaState(Box<reset_replica_state::ShareReplicaCommand>),
    ResetStatus(Box<reset_status::ShareReplicaCommand>),
    Resync(Box<resync::ShareReplicaCommand>),
    #[command(visible_alias = "show")]
    Show211(Box<show_211::ShareReplicaCommand>),
}

impl ShareReplicaCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareReplicaCommands::Create211(cmd) => cmd.take_action(parsed_args, session).await,
            ShareReplicaCommands::Delete211(cmd) => cmd.take_action(parsed_args, session).await,
            ShareReplicaCommands::ExportLocation(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareReplicaCommands::ForceDelete(cmd) => cmd.take_action(parsed_args, session).await,
            ShareReplicaCommands::List211(cmd) => cmd.take_action(parsed_args, session).await,
            ShareReplicaCommands::Promote(cmd) => cmd.take_action(parsed_args, session).await,
            ShareReplicaCommands::ResetReplicaState(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareReplicaCommands::ResetStatus(cmd) => cmd.take_action(parsed_args, session).await,
            ShareReplicaCommands::Resync(cmd) => cmd.take_action(parsed_args, session).await,
            ShareReplicaCommands::Show211(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
