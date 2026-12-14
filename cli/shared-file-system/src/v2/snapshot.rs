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

//! Shared file system `snapshot` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod access_list;
pub mod allow_access;
pub mod create;
pub mod delete;
pub mod deny_access;
pub mod export_location;
pub mod force_delete;
pub mod list_20;
pub mod manage;
pub mod metadata;
pub mod os_force_delete;
pub mod os_reset_status;
pub mod reset_status;
pub mod set;
pub mod show_20;
pub mod unmanage;

/// Snapshot commands
#[derive(Parser)]
pub struct SnapshotCommand {
    #[command(subcommand)]
    command: SnapshotCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum SnapshotCommands {
    AccessList(Box<access_list::AccessListCommand>),
    AllowAccess(Box<allow_access::SnapshotCommand>),
    Create(Box<create::SnapshotCommand>),
    Delete(Box<delete::SnapshotCommand>),
    DenyAccess(Box<deny_access::SnapshotCommand>),
    ExportLocation(Box<export_location::ExportLocationCommand>),
    ForceDelete(Box<force_delete::SnapshotCommand>),
    #[command(visible_alias = "list")]
    List20(Box<list_20::SnapshotsCommand>),
    Manage(Box<manage::ManageCommand>),
    Metadata(Box<metadata::MetadataCommand>),
    OsForceDelete(Box<os_force_delete::SnapshotCommand>),
    OsResetStatus(Box<os_reset_status::SnapshotCommand>),
    ResetStatus(Box<reset_status::SnapshotCommand>),
    Set(Box<set::SnapshotCommand>),
    #[command(visible_alias = "show")]
    Show20(Box<show_20::SnapshotCommand>),
    Unmanage(Box<unmanage::SnapshotCommand>),
}

impl SnapshotCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            SnapshotCommands::AccessList(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::AllowAccess(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::DenyAccess(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::ExportLocation(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::ForceDelete(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::List20(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::Manage(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::Metadata(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::OsForceDelete(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::OsResetStatus(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::ResetStatus(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::Show20(cmd) => cmd.take_action(parsed_args, session).await,
            SnapshotCommands::Unmanage(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
