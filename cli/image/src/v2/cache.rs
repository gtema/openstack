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

//! Glance image cache commands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod delete;
pub mod delete_all;
pub mod list;
pub mod set;

/// Glance image cache commands
#[derive(Parser)]
pub struct CacheCommand {
    /// subcommand
    #[command(subcommand)]
    command: CacheCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum CacheCommands {
    Delete(Box<delete::CacheCommand>),
    List(Box<list::CachesCommand>),
    Purge(Box<delete_all::CacheCommand>),
    Set(Box<set::CacheCommand>),
}

impl CacheCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            CacheCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            CacheCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            CacheCommands::Purge(cmd) => cmd.take_action(parsed_args, session).await,
            CacheCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
