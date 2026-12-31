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

//! Identity resources which the admin creates for the tests.

use crate::support::{Cleanup, osc_admin, run, run_json, unique_name};
use serde_json::Value;
use std::process::Command;

/// `osc identity` command of the admin.
pub fn identity(args: &[&str]) -> Command {
    let mut command = osc_admin();
    command.arg("identity").args(args);
    command
}

/// Whether the list has an entry with this `id`.
#[track_caller]
pub fn contains_id(list: &Value, id: &str) -> bool {
    list.as_array()
        .is_some_and(|items| items.iter().any(|item| item["id"].as_str() == Some(id)))
}

/// ID of the created resource.
#[track_caller]
fn id_of(created: &Value) -> String {
    let id = created["id"].as_str().unwrap_or_default();
    assert!(!id.is_empty(), "no id in {created}");
    id.to_string()
}

/// Resource which is deleted on drop.
pub struct Resource {
    pub id: String,
    _delete: Cleanup,
}

fn create(resource: &str, args: &[&str]) -> Resource {
    let name = unique_name();
    let mut command = identity(&[resource, "create", "--name", &name]);
    command.args(args);
    let created = run_json(command);
    let id = id_of(&created);
    Resource {
        _delete: Cleanup::new(identity(&[resource, "delete", &id])),
        id,
    }
}

pub fn project() -> Resource {
    create("project", &[])
}

pub fn user() -> Resource {
    create("user", &[])
}

pub fn group() -> Resource {
    create("group", &[])
}

pub fn role() -> Resource {
    create("role", &[])
}

/// Service of a made up type, so that the catalog of the other tests stays
/// usable.
pub fn service() -> Resource {
    let service_type = unique_name();
    create("service", &["--type", &service_type])
}

/// Domain, which has to be disabled before it can be deleted. The fields are
/// dropped in the order of declaration.
pub struct Domain {
    pub id: String,
    _disable: Cleanup,
    _delete: Cleanup,
}

pub fn domain() -> Domain {
    let name = unique_name();
    let created = run_json(identity(&["domain", "create", "--name", &name]));
    let id = id_of(&created);
    Domain {
        _disable: Cleanup::new(identity(&["domain", "set", &id, "--enabled", "false"])),
        _delete: Cleanup::new(identity(&["domain", "delete", &id])),
        id,
    }
}

/// Run the `osc identity` command of the admin and require it to succeed.
#[track_caller]
pub fn ok(args: &[&str]) {
    run(identity(args));
}

/// Run the `osc identity` command of the admin and return the parsed output.
#[track_caller]
pub fn json(args: &[&str]) -> Value {
    run_json(identity(args))
}
