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

//! Drivers commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod list;
pub mod property;
pub mod show;

/// Drivers
///
/// Drivers (hardware types) enabled in the baremetal service.
#[derive(Parser)]
pub struct DriverCommand {
    /// subcommand
    #[command(subcommand)]
    command: DriverCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum DriverCommands {
    List(Box<list::DriversCommand>),
    Property(Box<property::PropertyCommand>),
    Show(Box<show::DriverCommand>),
}

impl DriverCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            DriverCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            DriverCommands::Property(cmd) => cmd.take_action(parsed_args, session).await,
            DriverCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
