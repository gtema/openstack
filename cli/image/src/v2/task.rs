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

//! Glance task commands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create;
pub mod delete;
pub mod list;
pub mod show;

/// Glance task commands
#[derive(Parser)]
pub struct TaskCommand {
    /// subcommand
    #[command(subcommand)]
    command: TaskCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum TaskCommands {
    Create(Box<create::TaskCommand>),
    Delete(Box<delete::TaskCommand>),
    List(Box<list::TasksCommand>),
    Show(Box<show::TaskCommand>),
}

impl TaskCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            TaskCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            TaskCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            TaskCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            TaskCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
