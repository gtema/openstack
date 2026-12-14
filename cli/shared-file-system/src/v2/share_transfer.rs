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

//! Shared file system `share-transfer` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod accept;
pub mod create_277;
pub mod delete_277;
pub mod list_277;
pub mod show_277;

/// ShareTransfer commands
#[derive(Parser)]
pub struct ShareTransferCommand {
    #[command(subcommand)]
    command: ShareTransferCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareTransferCommands {
    Accept(Box<accept::AcceptCommand>),
    #[command(visible_alias = "create")]
    Create277(Box<create_277::ShareTransferCommand>),
    #[command(visible_alias = "delete")]
    Delete277(Box<delete_277::ShareTransferCommand>),
    #[command(visible_alias = "list")]
    List277(Box<list_277::ShareTransfersCommand>),
    #[command(visible_alias = "show")]
    Show277(Box<show_277::ShareTransferCommand>),
}

impl ShareTransferCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareTransferCommands::Accept(cmd) => cmd.take_action(parsed_args, session).await,
            ShareTransferCommands::Create277(cmd) => cmd.take_action(parsed_args, session).await,
            ShareTransferCommands::Delete277(cmd) => cmd.take_action(parsed_args, session).await,
            ShareTransferCommands::List277(cmd) => cmd.take_action(parsed_args, session).await,
            ShareTransferCommands::Show277(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
