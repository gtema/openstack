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

//! Nodes commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod allocation;
pub mod bios;
pub mod children;
pub mod create;
pub mod delete;
pub mod firmware;
pub mod history;
pub mod inventory;
pub mod list;
pub mod patch;
pub mod port;
pub mod portgroup;
pub mod show;
pub mod r#trait;
pub mod validate;
pub mod vif;
pub mod vmedia;
pub mod volume;

/// Nodes
///
/// Nodes are the physical machines managed by the baremetal service.
#[derive(Parser)]
pub struct NodeCommand {
    /// subcommand
    #[command(subcommand)]
    command: NodeCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum NodeCommands {
    Allocation(Box<allocation::AllocationCommand>),
    Bios(Box<bios::BiosCommand>),
    Children(Box<children::ChildrenCommand>),
    Create(Box<create::NodeCommand>),
    Delete(Box<delete::NodeCommand>),
    Firmware(Box<firmware::FirmwareCommand>),
    History(Box<history::HistoryCommand>),
    Inventory(Box<inventory::InventoryCommand>),
    List(Box<list::NodesCommand>),
    Patch(Box<patch::NodeCommand>),
    Port(Box<port::PortCommand>),
    Portgroup(Box<portgroup::PortgroupCommand>),
    Show(Box<show::NodeCommand>),
    Trait(Box<r#trait::TraitCommand>),
    Validate(Box<validate::ValidateCommand>),
    Vif(Box<vif::VifCommand>),
    Vmedia(Box<vmedia::VmediaCommand>),
    Volume(Box<volume::VolumeCommand>),
}

impl NodeCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            NodeCommands::Allocation(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Bios(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Children(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Firmware(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::History(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Inventory(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Patch(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Port(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Portgroup(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Trait(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Validate(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Vif(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Vmedia(cmd) => cmd.take_action(parsed_args, session).await,
            NodeCommands::Volume(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
