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

//! Chassis commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod create;
pub mod delete;
pub mod list;
pub mod patch;
pub mod show;

/// Chassis
///
/// A chassis groups nodes together; it is a legacy concept kept for compatibility.
#[derive(Parser)]
pub struct ChassisCommand {
    /// subcommand
    #[command(subcommand)]
    command: ChassisCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ChassisCommands {
    Create(Box<create::ChassisCommand>),
    Delete(Box<delete::ChassisCommand>),
    List(Box<list::ChassesCommand>),
    Patch(Box<patch::ChassisCommand>),
    Show(Box<show::ChassisCommand>),
}

impl ChassisCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ChassisCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            ChassisCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            ChassisCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            ChassisCommands::Patch(cmd) => cmd.take_action(parsed_args, session).await,
            ChassisCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
