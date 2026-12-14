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

//! Shared file system `security-service` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create;
pub mod delete;
pub mod list;
pub mod set;
pub mod show;

/// SecurityService commands
#[derive(Parser)]
pub struct SecurityServiceCommand {
    #[command(subcommand)]
    command: SecurityServiceCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum SecurityServiceCommands {
    Create(Box<create::SecurityServiceCommand>),
    Delete(Box<delete::SecurityServiceCommand>),
    List(Box<list::SecurityServicesCommand>),
    Set(Box<set::SecurityServiceCommand>),
    Show(Box<show::SecurityServiceCommand>),
}

impl SecurityServiceCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            SecurityServiceCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            SecurityServiceCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            SecurityServiceCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            SecurityServiceCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
            SecurityServiceCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
