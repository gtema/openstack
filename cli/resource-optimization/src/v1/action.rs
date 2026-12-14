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

//! Resource optimization `action` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod list;
pub mod set_15;
pub mod show;

/// Action commands
#[derive(Parser)]
pub struct ActionCommand {
    #[command(subcommand)]
    command: ActionCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ActionCommands {
    List(Box<list::ActionsCommand>),
    #[command(visible_alias = "set")]
    Set15(Box<set_15::ActionCommand>),
    Show(Box<show::ActionCommand>),
}

impl ActionCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ActionCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            ActionCommands::Set15(cmd) => cmd.take_action(parsed_args, session).await,
            ActionCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
