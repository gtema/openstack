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

//! Deploy templates commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod create_155;
pub mod delete_155;
pub mod list_155;
pub mod patch_155;
pub mod show_155;

/// Deploy templates
///
/// Deploy templates define custom deployment steps.
#[derive(Parser)]
pub struct DeployTemplateCommand {
    /// subcommand
    #[command(subcommand)]
    command: DeployTemplateCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum DeployTemplateCommands {
    #[command(visible_alias = "create")]
    Create155(Box<create_155::DeployTemplateCommand>),
    #[command(visible_alias = "delete")]
    Delete155(Box<delete_155::DeployTemplateCommand>),
    #[command(visible_alias = "list")]
    List155(Box<list_155::DeployTemplatesCommand>),
    #[command(visible_alias = "patch")]
    Patch155(Box<patch_155::DeployTemplateCommand>),
    #[command(visible_alias = "show")]
    Show155(Box<show_155::DeployTemplateCommand>),
}

impl DeployTemplateCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            DeployTemplateCommands::Create155(cmd) => cmd.take_action(parsed_args, session).await,
            DeployTemplateCommands::Delete155(cmd) => cmd.take_action(parsed_args, session).await,
            DeployTemplateCommands::List155(cmd) => cmd.take_action(parsed_args, session).await,
            DeployTemplateCommands::Patch155(cmd) => cmd.take_action(parsed_args, session).await,
            DeployTemplateCommands::Show155(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
