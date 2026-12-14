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

//! Shards commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod list_182;
pub mod show_182;

/// Shards
///
/// Shards used to partition nodes.
#[derive(Parser)]
pub struct ShardCommand {
    /// subcommand
    #[command(subcommand)]
    command: ShardCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShardCommands {
    #[command(visible_alias = "list")]
    List182(Box<list_182::ShardsCommand>),
    #[command(visible_alias = "show")]
    Show182(Box<show_182::ShardCommand>),
}

impl ShardCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShardCommands::List182(cmd) => cmd.take_action(parsed_args, session).await,
            ShardCommands::Show182(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
