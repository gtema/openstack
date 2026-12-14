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

//! Integration tests of OpenStackCLI

#[cfg(feature = "accelerator")]
mod accelerator;
mod api;
#[cfg(feature = "baremetal")]
mod baremetal;
#[cfg(feature = "block_storage")]
mod block_storage;
mod catalog;
#[cfg(feature = "compute")]
mod compute;
mod config;
#[cfg(feature = "container_infra")]
mod container_infrastructure_management;
#[cfg(feature = "dns")]
mod dns;
#[cfg(feature = "identity")]
mod identity;
#[cfg(feature = "image")]
mod image;
#[cfg(feature = "key_manager")]
mod key_manager;
#[cfg(feature = "load_balancer")]
mod load_balancer;
#[macro_use]
mod macros;
#[cfg(feature = "network")]
mod network;
#[cfg(feature = "object_store")]
mod object_store;
#[cfg(feature = "placement")]
mod placement;
#[cfg(feature = "resource_optimization")]
mod resource_optimization;
#[cfg(feature = "shared_file_system")]
mod shared_file_system;

use assert_cmd::prelude::*;
use clap::CommandFactory;
use std::process::Command;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.arg("--help");
    cmd.assert().success();

    Ok(())
}

/// Walks the whole clap command tree and panics on structural errors —
/// duplicate arg/group names (e.g. a subcommand field named `version`
/// colliding with the auto-generated `--version` flag), conflicting
/// short/long flags, etc. `clap::Command::build()` alone (via `--help`)
/// does not exercise every subcommand, so a per-subcommand arg collision
/// can slip past it; `debug_assert()` recurses into every subcommand.
#[test]
fn cli_tree_has_no_arg_collisions() {
    openstack_cli::Cli::command().debug_assert();
}
