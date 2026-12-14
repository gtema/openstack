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

//! Shared file system `subnet` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create_251;
pub mod delete_251;
pub mod list_251;
pub mod metadata;
pub mod show_251;

/// Subnet commands
#[derive(Parser)]
pub struct SubnetCommand {
    #[command(subcommand)]
    command: SubnetCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum SubnetCommands {
    #[command(visible_alias = "create")]
    Create251(Box<create_251::SubnetCommand>),
    #[command(visible_alias = "delete")]
    Delete251(Box<delete_251::SubnetCommand>),
    #[command(visible_alias = "list")]
    List251(Box<list_251::SubnetsCommand>),
    Metadata(Box<metadata::MetadataCommand>),
    #[command(visible_alias = "show")]
    Show251(Box<show_251::SubnetCommand>),
}

impl SubnetCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            SubnetCommands::Create251(cmd) => cmd.take_action(parsed_args, session).await,
            SubnetCommands::Delete251(cmd) => cmd.take_action(parsed_args, session).await,
            SubnetCommands::List251(cmd) => cmd.take_action(parsed_args, session).await,
            SubnetCommands::Metadata(cmd) => cmd.take_action(parsed_args, session).await,
            SubnetCommands::Show251(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
