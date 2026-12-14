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

//! Inspection rules commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod create_196;
pub mod delete_196;
pub mod list_196;
pub mod patch_196;
pub mod show_196;

/// Inspection rules
///
/// Inspection rules are applied to the data collected during inspection.
#[derive(Parser)]
pub struct InspectionRuleCommand {
    /// subcommand
    #[command(subcommand)]
    command: InspectionRuleCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum InspectionRuleCommands {
    #[command(visible_alias = "create")]
    Create196(Box<create_196::InspectionRuleCommand>),
    #[command(visible_alias = "delete")]
    Delete196(Box<delete_196::InspectionRuleCommand>),
    #[command(visible_alias = "list")]
    List196(Box<list_196::InspectionRulesCommand>),
    #[command(visible_alias = "patch")]
    Patch196(Box<patch_196::InspectionRuleCommand>),
    #[command(visible_alias = "show")]
    Show196(Box<show_196::InspectionRuleCommand>),
}

impl InspectionRuleCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            InspectionRuleCommands::Create196(cmd) => cmd.take_action(parsed_args, session).await,
            InspectionRuleCommands::Delete196(cmd) => cmd.take_action(parsed_args, session).await,
            InspectionRuleCommands::List196(cmd) => cmd.take_action(parsed_args, session).await,
            InspectionRuleCommands::Patch196(cmd) => cmd.take_action(parsed_args, session).await,
            InspectionRuleCommands::Show196(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
