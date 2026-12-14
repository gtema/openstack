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

//! Shared file system `type` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod add_project_access;
pub mod create;
pub mod default;
pub mod delete;
pub mod extra_spec;
pub mod list;
pub mod remove_project_access;
pub mod set;
pub mod share_type_access;
pub mod show;

/// Type commands
#[derive(Parser)]
pub struct TypeCommand {
    #[command(subcommand)]
    command: TypeCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum TypeCommands {
    AddProjectAccess(Box<add_project_access::TypeCommand>),
    Create(Box<create::TypeCommand>),
    Default(Box<default::DefaultCommand>),
    Delete(Box<delete::TypeCommand>),
    ExtraSpec(Box<extra_spec::ExtraSpecCommand>),
    List(Box<list::TypesCommand>),
    RemoveProjectAccess(Box<remove_project_access::TypeCommand>),
    Set(Box<set::TypeCommand>),
    ShareTypeAccess(Box<share_type_access::ShareTypeAccessCommand>),
    Show(Box<show::TypeCommand>),
}

impl TypeCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            TypeCommands::AddProjectAccess(cmd) => cmd.take_action(parsed_args, session).await,
            TypeCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            TypeCommands::Default(cmd) => cmd.take_action(parsed_args, session).await,
            TypeCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            TypeCommands::ExtraSpec(cmd) => cmd.take_action(parsed_args, session).await,
            TypeCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            TypeCommands::RemoveProjectAccess(cmd) => cmd.take_action(parsed_args, session).await,
            TypeCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
            TypeCommands::ShareTypeAccess(cmd) => cmd.take_action(parsed_args, session).await,
            TypeCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
