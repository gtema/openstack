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

//! Shared file system `group-spec` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create_231;
pub mod delete_231;
pub mod list_231;
pub mod set_231;
pub mod show_231;

/// GroupSpec commands
#[derive(Parser)]
pub struct GroupSpecCommand {
    #[command(subcommand)]
    command: GroupSpecCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum GroupSpecCommands {
    #[command(visible_alias = "create")]
    Create231(Box<create_231::GroupSpecCommand>),
    #[command(visible_alias = "delete")]
    Delete231(Box<delete_231::GroupSpecCommand>),
    #[command(visible_alias = "list")]
    List231(Box<list_231::GroupSpecsCommand>),
    #[command(visible_alias = "set")]
    Set231(Box<set_231::GroupSpecCommand>),
    #[command(visible_alias = "show")]
    Show231(Box<show_231::GroupSpecCommand>),
}

impl GroupSpecCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            GroupSpecCommands::Create231(cmd) => cmd.take_action(parsed_args, session).await,
            GroupSpecCommands::Delete231(cmd) => cmd.take_action(parsed_args, session).await,
            GroupSpecCommands::List231(cmd) => cmd.take_action(parsed_args, session).await,
            GroupSpecCommands::Set231(cmd) => cmd.take_action(parsed_args, session).await,
            GroupSpecCommands::Show231(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
