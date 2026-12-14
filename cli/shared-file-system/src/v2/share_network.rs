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

//! Shared file system `share-network` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod add_security_service;
pub mod add_security_service_check;
pub mod create;
pub mod delete;
pub mod list;
pub mod remove_security_service;
pub mod reset_status;
pub mod set;
pub mod share_network_subnet_create_check;
pub mod show;
pub mod subnet;
pub mod update_security_service;
pub mod update_security_service_check;

/// ShareNetwork commands
#[derive(Parser)]
pub struct ShareNetworkCommand {
    #[command(subcommand)]
    command: ShareNetworkCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareNetworkCommands {
    AddSecurityService(Box<add_security_service::ShareNetworkCommand>),
    AddSecurityServiceCheck(Box<add_security_service_check::ShareNetworkCommand>),
    Create(Box<create::ShareNetworkCommand>),
    Delete(Box<delete::ShareNetworkCommand>),
    List(Box<list::ShareNetworksCommand>),
    RemoveSecurityService(Box<remove_security_service::ShareNetworkCommand>),
    ResetStatus(Box<reset_status::ShareNetworkCommand>),
    Set(Box<set::ShareNetworkCommand>),
    ShareNetworkSubnetCreateCheck(Box<share_network_subnet_create_check::ShareNetworkCommand>),
    Show(Box<show::ShareNetworkCommand>),
    Subnet(Box<subnet::SubnetCommand>),
    UpdateSecurityService(Box<update_security_service::ShareNetworkCommand>),
    UpdateSecurityServiceCheck(Box<update_security_service_check::ShareNetworkCommand>),
}

impl ShareNetworkCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareNetworkCommands::AddSecurityService(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareNetworkCommands::AddSecurityServiceCheck(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareNetworkCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            ShareNetworkCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            ShareNetworkCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            ShareNetworkCommands::RemoveSecurityService(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareNetworkCommands::ResetStatus(cmd) => cmd.take_action(parsed_args, session).await,
            ShareNetworkCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
            ShareNetworkCommands::ShareNetworkSubnetCreateCheck(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareNetworkCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
            ShareNetworkCommands::Subnet(cmd) => cmd.take_action(parsed_args, session).await,
            ShareNetworkCommands::UpdateSecurityService(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareNetworkCommands::UpdateSecurityServiceCheck(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
        }
    }
}
