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

#[macro_use]
mod support;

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
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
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

/// Files which are not reachable through `mod` declarations are silently not
/// compiled, so their tests never run. A commented `// mod name;` line excludes
/// a module on purpose, e.g. a generated test of a command which is not exposed.
#[test]
fn every_test_file_is_compiled() -> Result<(), Box<dyn std::error::Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let mut reached = BTreeSet::new();
    walk_modules(&root.join("main.rs"), &mut reached)?;

    let mut orphans = Vec::new();
    let mut dirs = vec![root.clone()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") && !reached.contains(&path) {
                orphans.push(path.strip_prefix(&root)?.display().to_string());
            }
        }
    }
    orphans.sort();
    assert!(
        orphans.is_empty(),
        "files without a `mod` line: {orphans:#?}"
    );

    Ok(())
}

fn walk_modules(file: &Path, reached: &mut BTreeSet<PathBuf>) -> std::io::Result<()> {
    reached.insert(file.to_path_buf());
    let name = file
        .file_name()
        .and_then(|x| x.to_str())
        .unwrap_or_default();
    let base = match name {
        "main.rs" | "mod.rs" => file.parent().map(Path::to_path_buf),
        _ => Some(file.with_extension("")),
    }
    .unwrap_or_default();

    for line in std::fs::read_to_string(file)?.lines() {
        let line = line.trim();
        // An excluded module counts as reached, together with everything below.
        let excluded = line.starts_with("// mod ");
        let line = line.strip_prefix("// ").unwrap_or(line);
        let line = line.strip_prefix("pub ").unwrap_or(line);
        let line = line.strip_prefix("pub(crate) ").unwrap_or(line);
        let Some(module) = line.strip_prefix("mod ").and_then(|x| x.strip_suffix(';')) else {
            continue;
        };
        let module = module.trim_start_matches("r#");
        for child in [
            base.join(format!("{module}.rs")),
            base.join(module).join("mod.rs"),
        ] {
            if !child.is_file() {
                continue;
            }
            if excluded {
                exclude_modules(&child, reached)?;
            } else {
                walk_modules(&child, reached)?;
            }
        }
    }

    Ok(())
}

fn exclude_modules(file: &Path, reached: &mut BTreeSet<PathBuf>) -> std::io::Result<()> {
    reached.insert(file.to_path_buf());
    let dir = match file.file_name().and_then(|x| x.to_str()) {
        Some("mod.rs") => file.parent().map(Path::to_path_buf),
        _ => Some(file.with_extension("")),
    };
    if let Some(dir) = dir.filter(|x| x.is_dir()) {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            let path = if path.is_dir() {
                path.join("mod.rs")
            } else {
                path
            };
            if path.is_file() && path != file {
                exclude_modules(&path, reached)?;
            }
        }
    }

    Ok(())
}
