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

//! Shared file system `quota-class-set` command with subcommands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::AsyncOpenStack;

pub mod set_253;
pub mod set_262;
pub mod set_27;
pub mod set_280;
pub mod set_290;
pub mod show_27;

/// QuotaClassSet commands
#[derive(Parser)]
pub struct QuotaClassSetCommand {
    #[command(subcommand)]
    command: QuotaClassSetCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum QuotaClassSetCommands {
    #[command(visible_alias = "set")]
    Set290(Box<set_290::QuotaClassSetCommand>),
    Set280(Box<set_280::QuotaClassSetCommand>),
    Set262(Box<set_262::QuotaClassSetCommand>),
    Set253(Box<set_253::QuotaClassSetCommand>),
    Set27(Box<set_27::QuotaClassSetCommand>),
    #[command(visible_alias = "show")]
    Show27(Box<show_27::QuotaClassSetCommand>),
}

impl QuotaClassSetCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            QuotaClassSetCommands::Set290(cmd) => cmd.take_action(parsed_args, session).await,
            QuotaClassSetCommands::Set280(cmd) => cmd.take_action(parsed_args, session).await,
            QuotaClassSetCommands::Set262(cmd) => cmd.take_action(parsed_args, session).await,
            QuotaClassSetCommands::Set253(cmd) => cmd.take_action(parsed_args, session).await,
            QuotaClassSetCommands::Set27(cmd) => cmd.take_action(parsed_args, session).await,
            QuotaClassSetCommands::Show27(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
