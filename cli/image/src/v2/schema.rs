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

//! Glance Schemas

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod image;
pub mod images;
pub mod member;
pub mod members;
pub mod metadef;
pub mod task;
pub mod tasks;

/// Schemas
#[derive(Parser)]
pub struct SchemaCommand {
    /// subcommand
    #[command(subcommand)]
    command: SchemaCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum SchemaCommands {
    Image(Box<image::ImageCommand>),
    Images(Box<images::ImagesCommand>),
    Member(Box<member::MemberCommand>),
    Members(Box<members::MembersCommand>),
    Metadef(Box<metadef::MetadefCommand>),
    Task(Box<task::TaskCommand>),
    Tasks(Box<tasks::TasksCommand>),
}

impl SchemaCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            SchemaCommands::Image(cmd) => cmd.take_action(parsed_args, session).await,
            SchemaCommands::Images(cmd) => cmd.take_action(parsed_args, session).await,
            SchemaCommands::Member(cmd) => cmd.take_action(parsed_args, session).await,
            SchemaCommands::Members(cmd) => cmd.take_action(parsed_args, session).await,
            SchemaCommands::Metadef(cmd) => cmd.take_action(parsed_args, session).await,
            SchemaCommands::Task(cmd) => cmd.take_action(parsed_args, session).await,
            SchemaCommands::Tasks(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
