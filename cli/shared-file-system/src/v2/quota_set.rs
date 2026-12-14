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

//! Shared file system `quota-set` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod delete_27;
pub mod get_225;
pub mod set_27;
pub mod show_27;

/// QuotaSet commands
#[derive(Parser)]
pub struct QuotaSetCommand {
    #[command(subcommand)]
    command: QuotaSetCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum QuotaSetCommands {
    #[command(visible_alias = "delete")]
    Delete27(Box<delete_27::QuotaSetCommand>),
    #[command(visible_alias = "get")]
    Get225(Box<get_225::QuotaSetCommand>),
    #[command(visible_alias = "set")]
    Set27(Box<set_27::QuotaSetCommand>),
    #[command(visible_alias = "show")]
    Show27(Box<show_27::QuotaSetCommand>),
}

impl QuotaSetCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            QuotaSetCommands::Delete27(cmd) => cmd.take_action(parsed_args, session).await,
            QuotaSetCommands::Get225(cmd) => cmd.take_action(parsed_args, session).await,
            QuotaSetCommands::Set27(cmd) => cmd.take_action(parsed_args, session).await,
            QuotaSetCommands::Show27(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
