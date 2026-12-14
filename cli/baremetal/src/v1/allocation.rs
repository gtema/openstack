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

//! Allocations commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod create_152;
pub mod create_158;
pub mod delete_152;
pub mod list_152;
pub mod set_157;
pub mod set_160;
pub mod show_152;

/// Allocations
///
/// Allocations are used to reserve a node for a deployment based on a resource class and traits.
#[derive(Parser)]
pub struct AllocationCommand {
    /// subcommand
    #[command(subcommand)]
    command: AllocationCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum AllocationCommands {
    #[command(visible_alias = "create")]
    Create158(Box<create_158::AllocationCommand>),
    Create152(Box<create_152::AllocationCommand>),
    #[command(visible_alias = "delete")]
    Delete152(Box<delete_152::AllocationCommand>),
    #[command(visible_alias = "list")]
    List152(Box<list_152::AllocationsCommand>),
    #[command(visible_alias = "set")]
    Set160(Box<set_160::AllocationCommand>),
    Set157(Box<set_157::AllocationCommand>),
    #[command(visible_alias = "show")]
    Show152(Box<show_152::AllocationCommand>),
}

impl AllocationCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            AllocationCommands::Create158(cmd) => cmd.take_action(parsed_args, session).await,
            AllocationCommands::Create152(cmd) => cmd.take_action(parsed_args, session).await,
            AllocationCommands::Delete152(cmd) => cmd.take_action(parsed_args, session).await,
            AllocationCommands::List152(cmd) => cmd.take_action(parsed_args, session).await,
            AllocationCommands::Set160(cmd) => cmd.take_action(parsed_args, session).await,
            AllocationCommands::Set157(cmd) => cmd.take_action(parsed_args, session).await,
            AllocationCommands::Show152(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
