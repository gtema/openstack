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

//! Shared file system `export-location` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod list_232;
pub mod show_232;

/// ExportLocation commands
#[derive(Parser)]
pub struct ExportLocationCommand {
    #[command(subcommand)]
    command: ExportLocationCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ExportLocationCommands {
    #[command(visible_alias = "list")]
    List232(Box<list_232::ExportLocationsCommand>),
    #[command(visible_alias = "show")]
    Show232(Box<show_232::ExportLocationCommand>),
}

impl ExportLocationCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ExportLocationCommands::List232(cmd) => cmd.take_action(parsed_args, session).await,
            ExportLocationCommands::Show232(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
