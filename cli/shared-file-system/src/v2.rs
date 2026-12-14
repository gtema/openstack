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

//! Shared-file-system (Manila) API v1 command

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::{AsyncOpenStack, types::ServiceType};

pub mod availability_zone;
pub mod extension;
pub mod limit;
pub mod message;
pub mod quota_class_set;
pub mod quota_set;
pub mod resource_lock;
pub mod scheduler_stat;
pub mod security_service;
pub mod service;
pub mod share;
pub mod share_access_rule;
pub mod share_backup;
pub mod share_group;
pub mod share_group_snapshot;
pub mod share_group_type;
pub mod share_instance;
pub mod share_manage;
pub mod share_network;
pub mod share_replica;
pub mod share_server;
pub mod share_transfer;
pub mod share_unmanage;
pub mod snapshot;
pub mod snapshot_instance;
pub mod r#type;
pub mod version;

/// Shared-file-system (Manila) service operations
#[derive(Parser)]
pub struct SharedFileSystemCommand {
    /// Shared-file-system service resource
    #[command(subcommand)]
    command: SharedFileSystemCommands,
}

/// Shared-file-system resources commands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum SharedFileSystemCommands {
    AvailabilityZone(Box<availability_zone::AvailabilityZoneCommand>),
    Extension(Box<extension::ExtensionCommand>),
    Limit(Box<limit::LimitCommand>),
    Message(Box<message::MessageCommand>),
    QuotaClassSet(Box<quota_class_set::QuotaClassSetCommand>),
    QuotaSet(Box<quota_set::QuotaSetCommand>),
    ResourceLock(Box<resource_lock::ResourceLockCommand>),
    SchedulerStat(Box<scheduler_stat::SchedulerStatCommand>),
    SecurityService(Box<security_service::SecurityServiceCommand>),
    Service(Box<service::ServiceCommand>),
    Share(Box<share::ShareCommand>),
    ShareAccessRule(Box<share_access_rule::ShareAccessRuleCommand>),
    ShareBackup(Box<share_backup::ShareBackupCommand>),
    ShareGroup(Box<share_group::ShareGroupCommand>),
    ShareGroupSnapshot(Box<share_group_snapshot::ShareGroupSnapshotCommand>),
    ShareGroupType(Box<share_group_type::ShareGroupTypeCommand>),
    ShareInstance(Box<share_instance::ShareInstanceCommand>),
    ShareManage(Box<share_manage::ShareManageCommand>),
    ShareNetwork(Box<share_network::ShareNetworkCommand>),
    ShareReplica(Box<share_replica::ShareReplicaCommand>),
    ShareServer(Box<share_server::ShareServerCommand>),
    ShareTransfer(Box<share_transfer::ShareTransferCommand>),
    ShareUnmanage(Box<share_unmanage::ShareUnmanageCommand>),
    Snapshot(Box<snapshot::SnapshotCommand>),
    SnapshotInstance(Box<snapshot_instance::SnapshotInstanceCommand>),
    Type(Box<r#type::TypeCommand>),
    Version(Box<version::VersionCommand>),
}

impl SharedFileSystemCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        session
            .discover_service_endpoint(&ServiceType::SharedFileSystem)
            .await?;

        match &self.command {
            SharedFileSystemCommands::AvailabilityZone(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::Extension(cmd) => cmd.take_action(parsed_args, session).await,
            SharedFileSystemCommands::Limit(cmd) => cmd.take_action(parsed_args, session).await,
            SharedFileSystemCommands::Message(cmd) => cmd.take_action(parsed_args, session).await,
            SharedFileSystemCommands::QuotaClassSet(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::QuotaSet(cmd) => cmd.take_action(parsed_args, session).await,
            SharedFileSystemCommands::ResourceLock(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::SchedulerStat(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::SecurityService(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::Service(cmd) => cmd.take_action(parsed_args, session).await,
            SharedFileSystemCommands::Share(cmd) => cmd.take_action(parsed_args, session).await,
            SharedFileSystemCommands::ShareAccessRule(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareBackup(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareGroup(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareGroupSnapshot(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareGroupType(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareInstance(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareManage(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareNetwork(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareReplica(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareServer(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareTransfer(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::ShareUnmanage(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::Snapshot(cmd) => cmd.take_action(parsed_args, session).await,
            SharedFileSystemCommands::SnapshotInstance(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            SharedFileSystemCommands::Type(cmd) => cmd.take_action(parsed_args, session).await,
            SharedFileSystemCommands::Version(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
