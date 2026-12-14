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

//! Shared file system `share-backup` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create_280;
pub mod delete_280;
pub mod list_280;
pub mod reset_status;
pub mod restore;
pub mod set_280;
pub mod show_280;

/// ShareBackup commands
#[derive(Parser)]
pub struct ShareBackupCommand {
    #[command(subcommand)]
    command: ShareBackupCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareBackupCommands {
    #[command(visible_alias = "create")]
    Create280(Box<create_280::ShareBackupCommand>),
    #[command(visible_alias = "delete")]
    Delete280(Box<delete_280::ShareBackupCommand>),
    #[command(visible_alias = "list")]
    List280(Box<list_280::ShareBackupsCommand>),
    ResetStatus(Box<reset_status::ShareBackupCommand>),
    Restore(Box<restore::ShareBackupCommand>),
    #[command(visible_alias = "set")]
    Set280(Box<set_280::ShareBackupCommand>),
    #[command(visible_alias = "show")]
    Show280(Box<show_280::ShareBackupCommand>),
}

impl ShareBackupCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareBackupCommands::Create280(cmd) => cmd.take_action(parsed_args, session).await,
            ShareBackupCommands::Delete280(cmd) => cmd.take_action(parsed_args, session).await,
            ShareBackupCommands::List280(cmd) => cmd.take_action(parsed_args, session).await,
            ShareBackupCommands::ResetStatus(cmd) => cmd.take_action(parsed_args, session).await,
            ShareBackupCommands::Restore(cmd) => cmd.take_action(parsed_args, session).await,
            ShareBackupCommands::Set280(cmd) => cmd.take_action(parsed_args, session).await,
            ShareBackupCommands::Show280(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
