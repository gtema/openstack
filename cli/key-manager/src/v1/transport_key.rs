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

//! Key-manager transport_key commands
use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create;
pub mod delete;
pub mod list;
pub mod show;

/// TransportKey commands
#[derive(Parser)]
pub struct TransportKeyCommand {
    /// subcommand
    #[command(subcommand)]
    command: TransportKeyCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum TransportKeyCommands {
    Create(Box<create::TransportKeyCommand>),
    Delete(Box<delete::TransportKeyCommand>),
    List(Box<list::TransportKeiesCommand>),
    Show(Box<show::TransportKeyCommand>),
}

impl TransportKeyCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            TransportKeyCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            TransportKeyCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            TransportKeyCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            TransportKeyCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
