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

//! Node allocation commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod delete_152;
pub mod list_152;

/// Node allocation
///
/// Allocation of a node.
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
    #[command(visible_alias = "delete")]
    Delete152(Box<delete_152::AllocationCommand>),
    #[command(visible_alias = "list")]
    List152(Box<list_152::AllocationsCommand>),
}

impl AllocationCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            AllocationCommands::Delete152(cmd) => cmd.take_action(parsed_args, session).await,
            AllocationCommands::List152(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
