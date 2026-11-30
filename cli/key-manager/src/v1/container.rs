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

//! Key-manager container commands
use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod acl;
pub mod consumer;
pub mod create;
pub mod delete;
pub mod list;
pub mod secret;
pub mod show;

/// Container commands
#[derive(Parser)]
pub struct ContainerCommand {
    /// subcommand
    #[command(subcommand)]
    command: ContainerCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ContainerCommands {
    Acl(Box<acl::AclCommand>),
    Consumer(Box<consumer::ConsumerCommand>),
    Create(Box<create::ContainerCommand>),
    Delete(Box<delete::ContainerCommand>),
    List(Box<list::ContainersCommand>),
    Secret(Box<secret::SecretCommand>),
    Show(Box<show::ContainerCommand>),
}

impl ContainerCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ContainerCommands::Acl(cmd) => cmd.take_action(parsed_args, session).await,
            ContainerCommands::Consumer(cmd) => cmd.take_action(parsed_args, session).await,
            ContainerCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            ContainerCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            ContainerCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            ContainerCommands::Secret(cmd) => cmd.take_action(parsed_args, session).await,
            ContainerCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
