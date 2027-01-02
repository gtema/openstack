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

//! Block storage resources which the admin creates for the tests.

use crate::support::{Cleanup, osc_admin, run, run_json, unique_name};
use serde_json::Value;
use std::process::Command;

/// `osc block-storage` command of the admin.
pub fn volume(args: &[&str]) -> Command {
    let mut command = osc_admin();
    command.arg("block-storage").args(args);
    command
}

/// Run the command and require it to succeed.
#[track_caller]
pub fn ok(args: &[&str]) {
    run(volume(args));
}

/// Run the command and return the parsed output.
#[track_caller]
pub fn json(args: &[&str]) -> Value {
    run_json(volume(args))
}

/// Resource which is deleted on drop.
pub struct Resource {
    pub id: String,
    pub name: String,
    _delete: Cleanup,
}

fn resource(created: &Value, name: String, delete: Command) -> Resource {
    let id = created["id"].as_str().unwrap_or_default().to_string();
    assert!(!id.is_empty(), "no id in {created}");
    let mut delete = delete;
    delete.arg(&id);
    Resource {
        _delete: Cleanup::new(delete),
        id,
        name,
    }
}

/// Private volume type, so that other tests do not pick it. Created with
/// `osc api` while `type create` is broken.
pub fn volume_type() -> Resource {
    let name = unique_name();
    let body =
        format!(r#"{{"volume_type":{{"name":"{name}","os-volume-type-access:is_public":false}}}}"#);
    let mut create = osc_admin();
    create.args(["api", "volumev3", "types", "--method", "post"]);
    create.args(["--header", "content-type=application/json", "--body", &body]);
    let output = run(create);
    let response: Value = serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|e| panic!("invalid JSON ({e}): {output:?}"));
    resource(&response["volume_type"], name, volume(&["type", "delete"]))
}

pub fn qos_spec() -> Resource {
    let name = unique_name();
    let created = json(&["qos-spec", "create", "--name", &name]);
    // The CLI does not unwrap the response.
    resource(&created["qos_specs"], name, volume(&["qos-spec", "delete"]))
}

pub fn group_type() -> Resource {
    let name = unique_name();
    let created = json(&[
        "group-type",
        "create",
        "--name",
        &name,
        "--is-public",
        "false",
    ]);
    resource(&created, name, volume(&["group-type", "delete"]))
}

/// Project of the test.
pub fn project() -> Resource {
    let name = unique_name();
    let mut create = osc_admin();
    create.args(["identity", "project", "create", "--name", &name]);
    let created = run_json(create);
    let mut delete = osc_admin();
    delete.args(["identity", "project", "delete"]);
    resource(&created, name, delete)
}
