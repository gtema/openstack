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

//! Conductors commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod list_149;
pub mod show_149;

/// Conductors
///
/// Conductor services of the baremetal service (read-only).
#[derive(Parser)]
pub struct ConductorCommand {
    /// subcommand
    #[command(subcommand)]
    command: ConductorCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ConductorCommands {
    #[command(visible_alias = "list")]
    List149(Box<list_149::ConductorsCommand>),
    #[command(visible_alias = "show")]
    Show149(Box<show_149::ConductorCommand>),
}

impl ConductorCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ConductorCommands::List149(cmd) => cmd.take_action(parsed_args, session).await,
            ConductorCommands::Show149(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
