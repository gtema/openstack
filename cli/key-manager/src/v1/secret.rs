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

//! Key-manager secret commands
use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod acl;
pub mod consumer;
pub mod create;
pub mod delete;
pub mod list;
pub mod metadata;
pub mod payload;
pub mod show;

/// Secret commands
#[derive(Parser)]
pub struct SecretCommand {
    /// subcommand
    #[command(subcommand)]
    command: SecretCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum SecretCommands {
    Acl(Box<acl::AclCommand>),
    Consumer(Box<consumer::ConsumerCommand>),
    Create(Box<create::SecretCommand>),
    Delete(Box<delete::SecretCommand>),
    List(Box<list::SecretsCommand>),
    Metadata(Box<metadata::MetadataCommand>),
    Payload(Box<payload::PayloadCommand>),
    Show(Box<show::SecretCommand>),
}

impl SecretCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            SecretCommands::Acl(cmd) => cmd.take_action(parsed_args, session).await,
            SecretCommands::Consumer(cmd) => cmd.take_action(parsed_args, session).await,
            SecretCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            SecretCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            SecretCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            SecretCommands::Metadata(cmd) => cmd.take_action(parsed_args, session).await,
            SecretCommands::Payload(cmd) => cmd.take_action(parsed_args, session).await,
            SecretCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
