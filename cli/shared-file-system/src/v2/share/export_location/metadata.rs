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

//! Shared file system `metadata` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create_287;
pub mod delete_287;
pub mod list_287;
pub mod replace_287;
pub mod show_287;

/// Metadata commands
#[derive(Parser)]
pub struct MetadataCommand {
    #[command(subcommand)]
    command: MetadataCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum MetadataCommands {
    #[command(visible_alias = "create")]
    Create287(Box<create_287::MetadataCommand>),
    #[command(visible_alias = "delete")]
    Delete287(Box<delete_287::MetadataCommand>),
    #[command(visible_alias = "list")]
    List287(Box<list_287::MetadatasCommand>),
    #[command(visible_alias = "replace")]
    Replace287(Box<replace_287::MetadataCommand>),
    #[command(visible_alias = "show")]
    Show287(Box<show_287::MetadataCommand>),
}

impl MetadataCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            MetadataCommands::Create287(cmd) => cmd.take_action(parsed_args, session).await,
            MetadataCommands::Delete287(cmd) => cmd.take_action(parsed_args, session).await,
            MetadataCommands::List287(cmd) => cmd.take_action(parsed_args, session).await,
            MetadataCommands::Replace287(cmd) => cmd.take_action(parsed_args, session).await,
            MetadataCommands::Show287(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
