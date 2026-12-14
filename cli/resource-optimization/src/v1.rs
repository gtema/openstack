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

pub mod action;
pub mod action_plan;
pub mod audit;
pub mod audit_template;
pub mod data_model;
pub mod goal;
pub mod scoring_engine;
pub mod service;
pub mod strategy;
pub mod version;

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
pub enum ResourceOptimizationCommands {
    Action(Box<action::ActionCommand>),
    ActionPlan(Box<action_plan::ActionPlanCommand>),
    Audit(Box<audit::AuditCommand>),
    AuditTemplate(Box<audit_template::AuditTemplateCommand>),
    DataModel(Box<data_model::DataModelCommand>),
    Goal(Box<goal::GoalCommand>),
    ScoringEngine(Box<scoring_engine::ScoringEngineCommand>),
    Service(Box<service::ServiceCommand>),
    Strategy(Box<strategy::StrategyCommand>),
    Version(Box<version::VersionCommand>),
}

impl ResourceOptimizationCommand {
    /// Perform command action
    pub async fn take_action<C: CliArgs>(
        &self,
        parsed_args: &C,
        session: &mut AsyncOpenStack,
    ) -> Result<(), OpenStackCliError> {
        session
            .discover_service_endpoint(&ServiceType::ResourceOptimization)
            .await?;

        match &self.command {
            ResourceOptimizationCommands::Action(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ResourceOptimizationCommands::ActionPlan(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ResourceOptimizationCommands::Audit(cmd) => cmd.take_action(parsed_args, session).await,
            ResourceOptimizationCommands::AuditTemplate(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ResourceOptimizationCommands::DataModel(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ResourceOptimizationCommands::Goal(cmd) => cmd.take_action(parsed_args, session).await,
            ResourceOptimizationCommands::ScoringEngine(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ResourceOptimizationCommands::Service(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ResourceOptimizationCommands::Strategy(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
            ResourceOptimizationCommands::Version(cmd) => {
                cmd.take_action(parsed_args, session).await
            }
        }
    }
}
