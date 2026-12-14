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

//! Accelerator (Cyborg) API v1 command

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::{AsyncOpenStack, types::ServiceType};

pub mod accelerator_request;
pub mod attribute;
pub mod deployable;
pub mod device;
pub mod device_profile;
pub mod version;

/// Accelerator (Cyborg) service operations
#[derive(Parser)]
pub struct AcceleratorCommand {
    /// Accelerator service resource
    #[command(subcommand)]
    command: AcceleratorCommands,
}

/// Accelerator resources commands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum AcceleratorCommands {
    AcceleratorRequest(Box<accelerator_request::AcceleratorRequestCommand>),
    Attribute(Box<attribute::AttributeCommand>),
    Deployable(Box<deployable::DeployableCommand>),
    Device(Box<device::DeviceCommand>),
    DeviceProfile(Box<device_profile::DeviceProfileCommand>),
    Version(Box<version::VersionCommand>),
}

impl AcceleratorCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        session
            .discover_service_endpoint(&ServiceType::Accelerator)
            .await?;

        match &self.command {
            AcceleratorCommands::AcceleratorRequest(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            AcceleratorCommands::Attribute(cmd) => cmd.take_action(parsed_args, session).await,
            AcceleratorCommands::Deployable(cmd) => cmd.take_action(parsed_args, session).await,
            AcceleratorCommands::Device(cmd) => cmd.take_action(parsed_args, session).await,
            AcceleratorCommands::DeviceProfile(cmd) => cmd.take_action(parsed_args, session).await,
            AcceleratorCommands::Version(cmd) => cmd.take_action(parsed_args, session).await,
        }
    }
}
