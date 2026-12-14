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

//! Shared file system `share` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod access_list;
pub mod allow_access;
pub mod create_20;
pub mod delete;
pub mod deny_access;
pub mod export_location;
pub mod extend_264;
pub mod extend_27;
pub mod force_delete_27;
pub mod instance;
pub mod list_20;
pub mod manage;
pub mod metadata;
pub mod migration_cancel_222;
pub mod migration_complete_222;
pub mod migration_get_progress_222;
pub mod migration_start_229;
pub mod os_access_list;
pub mod os_allow_access;
pub mod os_deny_access;
pub mod os_extend_20;
pub mod os_force_delete_20;
pub mod os_reset_status_20;
pub mod os_shrink_20;
pub mod reset_status_27;
pub mod reset_task_state_222;
pub mod restore_269;
pub mod revert_227;
pub mod set;
pub mod show;
pub mod shrink_27;
pub mod soft_delete_269;
pub mod unmanage_27;

/// Share commands
#[derive(Parser)]
pub struct ShareCommand {
    #[command(subcommand)]
    command: ShareCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareCommands {
    AccessList(Box<access_list::ShareCommand>),
    AllowAccess(Box<allow_access::ShareCommand>),
    #[command(visible_alias = "create")]
    Create20(Box<create_20::ShareCommand>),
    Delete(Box<delete::ShareCommand>),
    DenyAccess(Box<deny_access::ShareCommand>),
    ExportLocation(Box<export_location::ExportLocationCommand>),
    #[command(visible_alias = "extend")]
    Extend264(Box<extend_264::ShareCommand>),
    Extend27(Box<extend_27::ShareCommand>),
    #[command(visible_alias = "force-delete")]
    ForceDelete27(Box<force_delete_27::ShareCommand>),
    Instance(Box<instance::InstanceCommand>),
    #[command(visible_alias = "list")]
    List20(Box<list_20::SharesCommand>),
    Manage(Box<manage::ManageCommand>),
    Metadata(Box<metadata::MetadataCommand>),
    #[command(visible_alias = "migration-cancel")]
    MigrationCancel222(Box<migration_cancel_222::ShareCommand>),
    #[command(visible_alias = "migration-complete")]
    MigrationComplete222(Box<migration_complete_222::ShareCommand>),
    #[command(visible_alias = "migration-get-progress")]
    MigrationGetProgress222(Box<migration_get_progress_222::ShareCommand>),
    #[command(visible_alias = "migration-start")]
    MigrationStart229(Box<migration_start_229::ShareCommand>),
    OsAccessList(Box<os_access_list::ShareCommand>),
    OsAllowAccess(Box<os_allow_access::ShareCommand>),
    OsDenyAccess(Box<os_deny_access::ShareCommand>),
    #[command(visible_alias = "os-extend")]
    OsExtend20(Box<os_extend_20::ShareCommand>),
    #[command(visible_alias = "os-force-delete")]
    OsForceDelete20(Box<os_force_delete_20::ShareCommand>),
    #[command(visible_alias = "os-reset-status")]
    OsResetStatus20(Box<os_reset_status_20::ShareCommand>),
    #[command(visible_alias = "os-shrink")]
    OsShrink20(Box<os_shrink_20::ShareCommand>),
    #[command(visible_alias = "reset-status")]
    ResetStatus27(Box<reset_status_27::ShareCommand>),
    #[command(visible_alias = "reset-task-state")]
    ResetTaskState222(Box<reset_task_state_222::ShareCommand>),
    #[command(visible_alias = "restore")]
    Restore269(Box<restore_269::ShareCommand>),
    #[command(visible_alias = "revert")]
    Revert227(Box<revert_227::ShareCommand>),
    Set(Box<set::ShareCommand>),
    Show(Box<show::ShareCommand>),
    #[command(visible_alias = "shrink")]
    Shrink27(Box<shrink_27::ShareCommand>),
    #[command(visible_alias = "soft-delete")]
    SoftDelete269(Box<soft_delete_269::ShareCommand>),
    #[command(visible_alias = "unmanage")]
    Unmanage27(Box<unmanage_27::ShareCommand>),
}

impl ShareCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareCommands::AccessList(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::AllowAccess(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Create20(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::DenyAccess(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::ExportLocation(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Extend264(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Extend27(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::ForceDelete27(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Instance(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::List20(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Manage(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Metadata(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::MigrationCancel222(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::MigrationComplete222(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::MigrationGetProgress222(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareCommands::MigrationStart229(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::OsAccessList(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::OsAllowAccess(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::OsDenyAccess(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::OsExtend20(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::OsForceDelete20(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::OsResetStatus20(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::OsShrink20(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::ResetStatus27(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::ResetTaskState222(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Restore269(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Revert227(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Shrink27(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::SoftDelete269(cmd) => cmd.take_action(parsed_args, session).await,
            ShareCommands::Unmanage27(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
