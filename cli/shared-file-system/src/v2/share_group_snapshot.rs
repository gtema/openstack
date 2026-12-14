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

//! Shared file system `share-group-snapshot` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create_231;
pub mod delete_231;
pub mod force_delete;
pub mod list_231;
pub mod member;
pub mod reset_status;
pub mod set_231;
pub mod show_231;

/// ShareGroupSnapshot commands
#[derive(Parser)]
pub struct ShareGroupSnapshotCommand {
    #[command(subcommand)]
    command: ShareGroupSnapshotCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareGroupSnapshotCommands {
    #[command(visible_alias = "create")]
    Create231(Box<create_231::ShareGroupSnapshotCommand>),
    #[command(visible_alias = "delete")]
    Delete231(Box<delete_231::ShareGroupSnapshotCommand>),
    ForceDelete(Box<force_delete::ShareGroupSnapshotCommand>),
    #[command(visible_alias = "list")]
    List231(Box<list_231::ShareGroupSnapshotsCommand>),
    Member(Box<member::MemberCommand>),
    ResetStatus(Box<reset_status::ShareGroupSnapshotCommand>),
    #[command(visible_alias = "set")]
    Set231(Box<set_231::ShareGroupSnapshotCommand>),
    #[command(visible_alias = "show")]
    Show231(Box<show_231::ShareGroupSnapshotCommand>),
}

impl ShareGroupSnapshotCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareGroupSnapshotCommands::Create231(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareGroupSnapshotCommands::Delete231(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareGroupSnapshotCommands::ForceDelete(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareGroupSnapshotCommands::List231(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupSnapshotCommands::Member(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupSnapshotCommands::ResetStatus(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareGroupSnapshotCommands::Set231(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupSnapshotCommands::Show231(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
