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

//! Node virtual media commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod create;
pub mod delete;
pub mod list;

/// Node virtual media
///
/// Virtual media attached to a node.
#[derive(Parser)]
pub struct VmediaCommand {
    /// subcommand
    #[command(subcommand)]
    command: VmediaCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum VmediaCommands {
    Create(Box<create::VmediaCommand>),
    Delete(Box<delete::VmediaCommand>),
    List(Box<list::VmediasCommand>),
}

impl VmediaCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            VmediaCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            VmediaCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            VmediaCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
