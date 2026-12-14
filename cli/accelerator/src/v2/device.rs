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

//! Accelerator `device` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod disable;
pub mod enable;
pub mod list;
pub mod show;

/// Devices
///
/// Devices are physical accelerators discovered by the Cyborg agent.
#[derive(Parser)]
pub struct DeviceCommand {
    #[command(subcommand)]
    command: DeviceCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum DeviceCommands {
    Disable(Box<disable::DisableCommand>),
    Enable(Box<enable::EnableCommand>),
    List(Box<list::DevicesCommand>),
    Show(Box<show::DeviceCommand>),
}

impl DeviceCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            DeviceCommands::Disable(cmd) => cmd.take_action(parsed_args, session).await,
            DeviceCommands::Enable(cmd) => cmd.take_action(parsed_args, session).await,
            DeviceCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            DeviceCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
