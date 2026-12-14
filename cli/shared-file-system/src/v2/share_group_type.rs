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

//! Shared file system `share-group-type` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod access;
pub mod add_project_access;
pub mod create;
pub mod default;
pub mod delete;
pub mod group_spec;
pub mod list_231;
pub mod remove_project_access;
pub mod show_231;

/// ShareGroupType commands
#[derive(Parser)]
pub struct ShareGroupTypeCommand {
    #[command(subcommand)]
    command: ShareGroupTypeCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareGroupTypeCommands {
    Access(Box<access::AccessCommand>),
    AddProjectAccess(Box<add_project_access::ShareGroupTypeCommand>),
    Create(Box<create::ShareGroupTypeCommand>),
    Default(Box<default::DefaultCommand>),
    Delete(Box<delete::ShareGroupTypeCommand>),
    GroupSpec(Box<group_spec::GroupSpecCommand>),
    #[command(visible_alias = "list")]
    List231(Box<list_231::ShareGroupTypesCommand>),
    RemoveProjectAccess(Box<remove_project_access::ShareGroupTypeCommand>),
    #[command(visible_alias = "show")]
    Show231(Box<show_231::ShareGroupTypeCommand>),
}

impl ShareGroupTypeCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareGroupTypeCommands::Access(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupTypeCommands::AddProjectAccess(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareGroupTypeCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupTypeCommands::Default(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupTypeCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupTypeCommands::GroupSpec(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupTypeCommands::List231(cmd) => cmd.take_action(parsed_args, session).await,
            ShareGroupTypeCommands::RemoveProjectAccess(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ShareGroupTypeCommands::Show231(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
