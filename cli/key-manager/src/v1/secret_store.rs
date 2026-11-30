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

//! Key-manager secret_store commands
use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod global_default;
pub mod list;
pub mod preferred;
pub mod show;

/// SecretStore commands
#[derive(Parser)]
pub struct SecretStoreCommand {
    /// subcommand
    #[command(subcommand)]
    command: SecretStoreCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum SecretStoreCommands {
    GlobalDefault(Box<global_default::GlobalDefaultCommand>),
    List(Box<list::SecretStoresCommand>),
    Preferred(Box<preferred::PreferredCommand>),
    Show(Box<show::SecretStoreCommand>),
}

impl SecretStoreCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            SecretStoreCommands::GlobalDefault(cmd) => cmd.take_action(parsed_args, session).await,
            SecretStoreCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            SecretStoreCommands::Preferred(cmd) => cmd.take_action(parsed_args, session).await,
            SecretStoreCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
