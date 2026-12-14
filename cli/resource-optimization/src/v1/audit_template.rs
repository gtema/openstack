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

//! Resource optimization `audit-template` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod create;
pub mod delete;
pub mod list;
pub mod set;
pub mod show;

/// AuditTemplate commands
#[derive(Parser)]
pub struct AuditTemplateCommand {
    #[command(subcommand)]
    command: AuditTemplateCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum AuditTemplateCommands {
    Create(Box<create::AuditTemplateCommand>),
    Delete(Box<delete::AuditTemplateCommand>),
    List(Box<list::AuditTemplatesCommand>),
    Set(Box<set::AuditTemplateCommand>),
    Show(Box<show::AuditTemplateCommand>),
}

impl AuditTemplateCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            AuditTemplateCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            AuditTemplateCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            AuditTemplateCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            AuditTemplateCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
            AuditTemplateCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
