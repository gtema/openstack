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

//! Placement resources which the admin creates for the tests. They use an own
//! provider, resource class and trait, so the scheduler is not affected.

use crate::support::{Cleanup, osc_admin, run, run_json, unique_name};
use rand::RngExt;
use serde_json::Value;
use std::process::Command;

/// `osc placement` command of the admin.
pub fn placement(args: &[&str]) -> Command {
    let mut command = osc_admin();
    command.arg("placement").args(args);
    command
}

/// Run the `osc placement` command and require it to succeed.
#[track_caller]
pub fn ok(args: &[&str]) {
    run(placement(args));
}

/// Run the `osc placement` command and return the parsed output.
#[track_caller]
pub fn json(args: &[&str]) -> Value {
    run_json(placement(args))
}

/// Name for a custom resource class or trait.
pub fn custom_name() -> String {
    format!("CUSTOM_{}", unique_name().to_uppercase().replace('-', "_"))
}

/// Random UUID of a consumer or an aggregate.
pub fn uuid() -> String {
    let id: u128 = rand::rng().random();
    let hex = format!("{id:032x}");
    format!(
        "{}-{}-4{}-8{}-{}",
        &hex[..8],
        &hex[8..12],
        &hex[13..16],
        &hex[17..20],
        &hex[20..]
    )
}

/// Resource which is deleted on drop.
pub struct Resource {
    pub id: String,
    _delete: Cleanup,
}

pub fn resource_provider() -> Resource {
    let id = uuid();
    ok(&[
        "resource-provider",
        "create114",
        "--name",
        &unique_name(),
        "--uuid",
        &id,
    ]);
    Resource {
        _delete: Cleanup::new(placement(&["resource-provider", "delete", &id])),
        id,
    }
}

/// Run the command which creates the resource class until the class exists.
///
/// Placement picks the id of a new class itself, so concurrent creations
/// collide: the API then answers `409`, or `204` to `set`, and creates
/// nothing.
#[track_caller]
pub fn create_class(args: &[&str], name: &str) {
    let succeeds = |args: &[&str]| placement(args).output().is_ok_and(|x| x.status.success());
    let created = (0..10).any(|_| {
        succeeds(args);
        succeeds(&["resource-class", "show12", name])
    });
    assert!(created, "resource class {name} is not created");
}

/// Custom resource class. Declare it before the provider which has inventory of
/// it, so that the provider is deleted first.
pub fn resource_class() -> Resource {
    let id = custom_name();
    create_class(&["resource-class", "create12", "--name", &id], &id);
    Resource {
        _delete: Cleanup::new(placement(&["resource-class", "delete12", &id])),
        id,
    }
}

/// Custom trait. Declare it before the provider which has it.
pub fn custom_trait() -> Resource {
    let id = custom_name();
    ok(&["trait", "set16", &id]);
    Resource {
        _delete: Cleanup::new(placement(&["trait", "delete16", &id])),
        id,
    }
}

/// Current generation of the provider, required by its updates.
#[track_caller]
pub fn generation(provider: &str) -> String {
    let shown = json(&["resource-provider", "show", provider]);
    let generation = &shown["generation"];
    assert!(generation.is_i64(), "no generation in {shown}");
    generation.to_string()
}
