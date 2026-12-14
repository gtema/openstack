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

//! Shared file system `pool` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod get_20;
pub mod list_20;

/// Pool commands
#[derive(Parser)]
pub struct PoolCommand {
    #[command(subcommand)]
    command: PoolCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum PoolCommands {
    #[command(visible_alias = "get")]
    Get20(Box<get_20::PoolCommand>),
    #[command(visible_alias = "list")]
    List20(Box<list_20::PoolsCommand>),
}

impl PoolCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            PoolCommands::Get20(cmd) => cmd.take_action(parsed_args, session).await,
            PoolCommands::List20(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
