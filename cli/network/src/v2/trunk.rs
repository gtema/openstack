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
//! Trunk commands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod add_subports;
pub mod create;
pub mod delete;
pub mod get_subports;
pub mod list;
pub mod remove_subports;
pub mod set;
pub mod show;
pub mod tag;

/// Trunk commands
#[derive(Parser)]
pub struct TrunkCommand {
    /// subcommand
    #[command(subcommand)]
    command: TrunkCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum TrunkCommands {
    AddSubports(Box<add_subports::TrunkCommand>),
    Create(Box<create::TrunkCommand>),
    Delete(Box<delete::TrunkCommand>),
    GetSubports(Box<get_subports::TrunkCommand>),
    List(Box<list::TrunksCommand>),
    RemoveSubports(Box<remove_subports::TrunkCommand>),
    Set(Box<set::TrunkCommand>),
    Show(Box<show::TrunkCommand>),
    Tag(Box<tag::TagCommand>),
}

impl TrunkCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            TrunkCommands::AddSubports(cmd) => cmd.take_action(parsed_args, session).await,
            TrunkCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            TrunkCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            TrunkCommands::GetSubports(cmd) => cmd.take_action(parsed_args, session).await,
            TrunkCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            TrunkCommands::RemoveSubports(cmd) => cmd.take_action(parsed_args, session).await,
            TrunkCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
            TrunkCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
            TrunkCommands::Tag(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
