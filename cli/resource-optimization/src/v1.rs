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

//! Resource-optimization (Watcher) API v1 command

use clap::{Parser, Subcommand};

use openstack_cli_core::{cli::CliArgs, error::OpenStackCliError};
use openstack_sdk::{AsyncOpenStack, types::ServiceType};

/// Resource-optimization (Watcher) service operations
#[derive(Parser)]
pub struct ResourceOptimizationCommand {
    /// Resource-optimization service resource
    #[command(subcommand)]
    command: ResourceOptimizationCommands,
}

/// Resource-optimization resources commands
#[allow(missing_docs)]
#[derive(Subcommand)]
pub enum ResourceOptimizationCommands {}

impl ResourceOptimizationCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        _parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        session
            .discover_service_endpoint(&ServiceType::ResourceOptimization)
            .await?;

        Ok(())
    }
}
