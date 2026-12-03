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

//! Glance `Image` resource commands

use clap::{Parser, Subcommand};

use openstack_sdk::AsyncOpenStack;

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};

pub mod create;
pub mod deactivate;
pub mod delete;
/// Image data operations
pub mod file {
    pub mod download;
    pub mod upload;
}
pub mod import_26;
pub mod list;
pub mod location;
pub mod member;
pub mod patch;
pub mod reactivate;
pub mod show;
pub mod stage_26;
pub mod tag;
pub mod task;

/// Image (Glance) commands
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
    Create(Box<create::ImageCommand>),
    /// Deactivates an image. (Since Image API v2.3)
    ///
    /// By default, this operation is restricted to administrators only.
    #[command(about = "Deactivate image")]
    Deactivate(Box<deactivate::ImageCommand>),
    Delete(Box<delete::ImageCommand>),
    Download(Box<file::download::FileCommand>),
    #[command(visible_alias = "import")]
    Import26(Box<import_26::ImageCommand>),
    List(Box<list::ImagesCommand>),
    Location(Box<location::LocationCommand>),
    Member(Box<member::MemberCommand>),
    /// Reactivates an image. (Since Image API v2.3)
    ///
    /// By default, this operation is restricted to administrators only
    #[command(about = "Reactivate image")]
    Reactivate(Box<reactivate::ImageCommand>),
    Set(Box<patch::ImageCommand>),
    Show(Box<show::ImageCommand>),
    #[command(visible_alias = "stage")]
    Stage26(Box<stage_26::ImageCommand>),
    Tag(Box<tag::TagCommand>),
    Task(Box<task::TaskCommand>),
    Upload(Box<file::upload::FileCommand>),
}

impl ImageCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        match &self.command {
            ImageCommands::Create(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Deactivate(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Delete(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Download(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Import26(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::List(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Location(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Member(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Reactivate(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Set(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Show(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Stage26(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Tag(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Task(cmd) => cmd.take_action(parsed_args, session).await,
            ImageCommands::Upload(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
