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

//! Compute resources which the admin creates for the tests.

use crate::support::{Cleanup, osc_admin, run, run_json, unique_name};
use serde_json::Value;
use std::process::Command;

/// `osc` command of the admin.
pub fn admin(args: &[&str]) -> Command {
    let mut command = osc_admin();
    command.args(args);
    command
}

/// Run the `osc compute` command of the admin.
#[track_caller]
pub fn ok(args: &[&str]) {
    let mut command = admin(&["compute"]);
    command.args(args);
    run(command);
}

/// Run the `osc compute` command of the admin and return the parsed output.
#[track_caller]
pub fn json(args: &[&str]) -> Value {
    let mut command = admin(&["compute"]);
    command.args(args);
    run_json(command)
}

/// Entry of the list with this value of the `key`.
pub fn find<'a>(list: &'a Value, key: &str, value: &str) -> Option<&'a Value> {
    list.as_array()?.iter().find(|item| item[key] == value)
}

/// Resource which is deleted on drop.
pub struct Resource {
    pub id: String,
    pub name: String,
    _delete: Cleanup,
}

fn resource(created: &Value, name: String, delete: &[&str]) -> Resource {
    let id = match &created["id"] {
        Value::String(id) => id.clone(),
        Value::Number(id) => id.to_string(),
        _ => panic!("no id in {created}"),
    };
    let mut command = admin(delete);
    command.arg(&id);
    Resource {
        _delete: Cleanup::new(command),
        id,
        name,
    }
}

/// Private flavor, so that other tests do not pick it.
pub fn flavor() -> Resource {
    let name = unique_name();
    let created = json(&[
        "flavor",
        "create255",
        "--name",
        &name,
        "--ram",
        "64",
        "--vcpus",
        "1",
        "--disk",
        "0",
        "--os-flavor-access-is-public",
        "false",
    ]);
    resource(&created, name, &["compute", "flavor", "delete"])
}

/// Host aggregate without an availability zone, so it does not affect the
/// scheduling.
pub fn aggregate() -> Resource {
    let name = unique_name();
    let created = json(&["aggregate", "create21", "--name", &name]);
    resource(&created, name, &["compute", "aggregate", "delete"])
}

/// Project of the test.
pub fn project() -> Resource {
    let name = unique_name();
    let created = run_json(admin(&["identity", "project", "create", "--name", &name]));
    resource(&created, name, &["identity", "project", "delete"])
}
