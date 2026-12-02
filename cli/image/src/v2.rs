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

//! Image v2 commands

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::{AsyncOpenStack, types::ServiceType};

pub mod cache;
pub mod image;
pub mod info;
pub mod metadef;
pub mod schema;
pub mod store;
pub mod task;

/// Image service operations
#[derive(Parser)]
pub struct ImageCommand {
    /// subcommand
    #[command(subcommand)]
    command: ImageCommands,
}

/// Supported subcommands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ImageCommands {
    /// Cache commands
    Cache(Box<cache::CacheCommand>),
    /// Image commands
    Image(Box<image::ImageCommand>),
    /// Service information commands
    Info(Box<info::InfoCommand>),
    /// Metadef commands
    Metadef(Box<metadef::MetadefCommand>),
    /// Schema commands
    Schema(Box<schema::SchemaCommand>),
    /// Store commands
    Store(Box<store::StoreCommand>),
    /// Task commands
    Task(Box<task::TaskCommand>),
}

impl ImageCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        session
            .discover_service_endpoint(&ServiceType::Image)
            .await?;

        match &self.command {
            ImageCommands::Cache(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Image(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Info(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Metadef(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Schema(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Store(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Task(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
