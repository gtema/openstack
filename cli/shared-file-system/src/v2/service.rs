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

//! Shared file system `service` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod ensure_share;
pub mod list_27;
pub mod set_27;

/// Service commands
#[derive(Parser)]
pub struct ServiceCommand {
    #[command(subcommand)]
    command: ServiceCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ServiceCommands {
    EnsureShare(Box<ensure_share::EnsureShareCommand>),
    #[command(visible_alias = "list")]
    List27(Box<list_27::ServicesCommand>),
    #[command(visible_alias = "set")]
    Set27(Box<set_27::ServiceCommand>),
}

impl ServiceCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ServiceCommands::EnsureShare(cmd) => cmd.take_action(parsed_args, session).await,
            ServiceCommands::List27(cmd) => cmd.take_action(parsed_args, session).await,
            ServiceCommands::Set27(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
