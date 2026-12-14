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

//! Shared file system `share-server` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod delete;
pub mod details;
pub mod list;
pub mod manage;
pub mod migration_cancel;
pub mod migration_check;
pub mod migration_complete;
pub mod migration_get_progress;
pub mod migration_start;
pub mod reset_status;
pub mod reset_task_state;
pub mod show;
pub mod unmanage;

/// ShareServer commands
#[derive(Parser)]
pub struct ShareServerCommand {
    #[command(subcommand)]
    command: ShareServerCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareServerCommands {
    Delete(Box<delete::ShareServerCommand>),
    Details(Box<details::DetailsCommand>),
    List(Box<list::ShareServersCommand>),
    Manage(Box<manage::ManageCommand>),
    MigrationCancel(Box<migration_cancel::ShareServerCommand>),
    MigrationCheck(Box<migration_check::ShareServerCommand>),
    MigrationComplete(Box<migration_complete::ShareServerCommand>),
    MigrationGetProgress(Box<migration_get_progress::ShareServerCommand>),
    MigrationStart(Box<migration_start::ShareServerCommand>),
    ResetStatus(Box<reset_status::ShareServerCommand>),
    ResetTaskState(Box<reset_task_state::ShareServerCommand>),
    Show(Box<show::ShareServerCommand>),
    Unmanage(Box<unmanage::ShareServerCommand>),
}

impl ShareServerCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareServerCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            ShareServerCommands::Details(cmd) => cmd.take_action(parsed_args, session).await,
            ShareServerCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            ShareServerCommands::Manage(cmd) => cmd.take_action(parsed_args, session).await,
            ShareServerCommands::MigrationCancel(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareServerCommands::MigrationCheck(cmd) => cmd.take_action(parsed_args, session).await,
            ShareServerCommands::MigrationComplete(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareServerCommands::MigrationGetProgress(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareServerCommands::MigrationStart(cmd) => cmd.take_action(parsed_args, session).await,
            ShareServerCommands::ResetStatus(cmd) => cmd.take_action(parsed_args, session).await,
            ShareServerCommands::ResetTaskState(cmd) => cmd.take_action(parsed_args, session).await,
            ShareServerCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
            ShareServerCommands::Unmanage(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
