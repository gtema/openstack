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

//! Shared file system `share-access-rule` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod list_245;
pub mod metadata;
pub mod set_288;
pub mod show_245;

/// ShareAccessRule commands
#[derive(Parser)]
pub struct ShareAccessRuleCommand {
    #[command(subcommand)]
    command: ShareAccessRuleCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ShareAccessRuleCommands {
    #[command(visible_alias = "list")]
    List245(Box<list_245::ShareAccessRulesCommand>),
    Metadata(Box<metadata::MetadataCommand>),
    #[command(visible_alias = "set")]
    Set288(Box<set_288::ShareAccessRuleCommand>),
    #[command(visible_alias = "show")]
    Show245(Box<show_245::ShareAccessRuleCommand>),
}

impl ShareAccessRuleCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ShareAccessRuleCommands::List245(cmd) => cmd.take_action(parsed_args, session).await,
            ShareAccessRuleCommands::Metadata(cmd) => cmd.take_action(parsed_args, session).await,
            ShareAccessRuleCommands::Set288(cmd) => cmd.take_action(parsed_args, session).await,
            ShareAccessRuleCommands::Show245(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
