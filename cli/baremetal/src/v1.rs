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

//! Baremetal (Ironic) API v1 command

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::{AsyncOpenStack, types::ServiceType};

pub mod allocation;
pub mod chassis;
pub mod conductor;
pub mod continue_inspection;
pub mod deploy_template;
pub mod driver;
pub mod event;
pub mod heartbeat;
pub mod inspection_rule;
pub mod lookup;
pub mod node;
pub mod port;
pub mod portgroup;
pub mod runbook;
pub mod shard;
pub mod volume;

/// Baremetal (Ironic) service operations
#[derive(Parser)]
pub struct BaremetalCommand {
    /// Baremetal service resource
    #[command(subcommand)]
    command: BaremetalCommands,
}

/// Baremetal resources commands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum BaremetalCommands {
    Allocation(Box<allocation::AllocationCommand>),
    Chassis(Box<chassis::ChassisCommand>),
    Conductor(Box<conductor::ConductorCommand>),
    ContinueInspection(Box<continue_inspection::ContinueInspectionCommand>),
    DeployTemplate(Box<deploy_template::DeployTemplateCommand>),
    Driver(Box<driver::DriverCommand>),
    Event(Box<event::EventCommand>),
    Heartbeat(Box<heartbeat::HeartbeatCommand>),
    InspectionRule(Box<inspection_rule::InspectionRuleCommand>),
    Lookup(Box<lookup::LookupCommand>),
    Node(Box<node::NodeCommand>),
    Port(Box<port::PortCommand>),
    Portgroup(Box<portgroup::PortgroupCommand>),
    Runbook(Box<runbook::RunbookCommand>),
    Shard(Box<shard::ShardCommand>),
    Volume(Box<volume::VolumeCommand>),
}

impl BaremetalCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        session
            .discover_service_endpoint(&ServiceType::Baremetal)
            .await?;

        match &self.command {
            BaremetalCommands::Allocation(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Chassis(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Conductor(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::ContinueInspection(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            BaremetalCommands::DeployTemplate(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Driver(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Event(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Heartbeat(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::InspectionRule(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Lookup(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Node(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Port(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Portgroup(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Runbook(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Shard(cmd) => cmd.take_action(parsed_args, session).await,
            BaremetalCommands::Volume(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
