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

//! Node BIOS settings commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod list_140;
pub mod show_140;

/// Node BIOS settings
///
/// BIOS settings of a node.
#[derive(Parser)]
pub struct BiosCommand {
    /// subcommand
    #[command(subcommand)]
    command: BiosCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum BiosCommands {
    #[command(visible_alias = "list")]
    List140(Box<list_140::BiosesCommand>),
    #[command(visible_alias = "show")]
    Show140(Box<show_140::BiosCommand>),
}

impl BiosCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            BiosCommands::List140(cmd) => cmd.take_action(parsed_args, session).await,
            BiosCommands::Show140(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
