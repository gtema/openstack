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

//! Shared file system `share-group` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create_231;
pub mod delete_231;
pub mod force_delete;
pub mod list_231;
pub mod reset_status;
pub mod set_231;
pub mod show_231;

/// ShareGroup commands
#[derive(Parser)]
pub struct ShareGroupCommand {
    #[command(subcommand)]
    command: ShareGroupCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareGroupCommands {
    #[command(visible_alias = "create")]
    Create231(Box<create_231::ShareGroupCommand>),
    #[command(visible_alias = "delete")]
    Delete231(Box<delete_231::ShareGroupCommand>),
    ForceDelete(Box<force_delete::ShareGroupCommand>),
    #[command(visible_alias = "list")]
    List231(Box<list_231::ShareGroupsCommand>),
    ResetStatus(Box<reset_status::ShareGroupCommand>),
    #[command(visible_alias = "set")]
    Set231(Box<set_231::ShareGroupCommand>),
    #[command(visible_alias = "show")]
    Show231(Box<show_231::ShareGroupCommand>),
}

impl ShareGroupCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareGroupCommands::Create231(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupCommands::Delete231(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupCommands::ForceDelete(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupCommands::List231(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupCommands::ResetStatus(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupCommands::Set231(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupCommands::Show231(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
