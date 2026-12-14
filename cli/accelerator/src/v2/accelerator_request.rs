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

//! Accelerator `accelerator_request` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create;
pub mod delete_all;
pub mod list;
pub mod set;
pub mod show;

/// Accelerator Requests
///
/// Accelerator requests (ARQs) bind device profiles to accelerator devices for an instance.
#[derive(Parser)]
pub struct AcceleratorRequestCommand {
    #[command(subcommand)]
    command: AcceleratorRequestCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum AcceleratorRequestCommands {
    Create(Box<create::AcceleratorRequestCommand>),
    DeleteAll(Box<delete_all::AcceleratorRequestCommand>),
    List(Box<list::AcceleratorRequestsCommand>),
    Set(Box<set::AcceleratorRequestCommand>),
    Show(Box<show::AcceleratorRequestCommand>),
}

impl AcceleratorRequestCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            AcceleratorRequestCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            AcceleratorRequestCommands::DeleteAll(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            AcceleratorRequestCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            AcceleratorRequestCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
            AcceleratorRequestCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
