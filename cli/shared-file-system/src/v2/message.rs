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

//! Shared file system `message` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod delete_237;
pub mod list_237;
pub mod show_237;

/// Message commands
#[derive(Parser)]
pub struct MessageCommand {
    #[command(subcommand)]
    command: MessageCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum MessageCommands {
    #[command(visible_alias = "delete")]
    Delete237(Box<delete_237::MessageCommand>),
    #[command(visible_alias = "list")]
    List237(Box<list_237::MessagesCommand>),
    #[command(visible_alias = "show")]
    Show237(Box<show_237::MessageCommand>),
}

impl MessageCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            MessageCommands::Delete237(cmd) => cmd.take_action(parsed_args, session).await,
            MessageCommands::List237(cmd) => cmd.take_action(parsed_args, session).await,
            MessageCommands::Show237(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
