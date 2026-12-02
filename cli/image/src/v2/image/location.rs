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

//! Glance image `location` commands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create;
pub mod list;

/// Glance image `location` commands
#[derive(Parser)]
pub struct LocationCommand {
    /// subcommand
    #[command(subcommand)]
    command: LocationCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum LocationCommands {
    Create(Box<create::LocationCommand>),
    List(Box<list::LocationsCommand>),
}

impl LocationCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            LocationCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            LocationCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
