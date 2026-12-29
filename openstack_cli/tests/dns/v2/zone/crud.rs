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

use crate::support::{Cleanup, osc, run, run_fail, run_json, unique_name};
use serde_json::Value;
use std::process::Command;

/// Primary zone, removed on drop.
pub(crate) struct Zone {
    pub(crate) id: String,
    pub(crate) name: String,
    _cleanup: Cleanup,
}

/// Command of the `osc dns` group.
pub(crate) fn dns_command(args: &[&str]) -> Command {
    let mut command = osc();
    command.arg("dns").args(args);
    command
}

/// ID of the created or shown resource.
#[track_caller]
pub(crate) fn id_of(resource: &Value) -> String {
    resource["id"]
        .as_str()
        .unwrap_or_else(|| panic!("resource has no ID: {resource}"))
        .to_string()
}

/// Entries of the list.
#[track_caller]
pub(crate) fn entries(command: Command) -> Vec<Value> {
    run_json(command)
        .as_array()
        .expect("list returns an array")
        .clone()
}

/// Create a primary zone and wait until it is active.
pub(crate) fn create_zone() -> Zone {
    let name = format!("{}.example.com.", unique_name().to_lowercase());
    let id = id_of(&run_json(dns_command(&[
        "zone",
        "create",
        "--name",
        &name,
        "--email",
        "admin@example.com",
        "--type",
        "primary",
        "--wait",
    ])));
    let cleanup = Cleanup::new(dns_command(&["zone", "delete", &id, "--wait"]));
    Zone {
        id,
        name,
        _cleanup: cleanup,
    }
}

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("dns");

    let zone = create_zone();
    let show = || run_json(dns_command(&["zone", "show", &zone.id]));

    let shown = show();
    assert_eq!(shown["name"], zone.name.as_str(), "{shown}");
    assert_eq!(shown["status"], "ACTIVE", "{shown}");

    let listed = entries(dns_command(&["zone", "list", "--name", &zone.name]));
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert_eq!(id_of(&listed[0]), zone.id);

    run(dns_command(&[
        "zone",
        "set",
        &zone.id,
        "--description",
        "updated",
        "--ttl",
        "1200",
    ]));
    let shown = show();
    assert_eq!(shown["description"], "updated", "{shown}");
    assert_eq!(shown["ttl"], 1200, "{shown}");

    run(dns_command(&["zone", "delete", &zone.id, "--wait"]));
    run_fail(dns_command(&["zone", "show", &zone.id]));

    Ok(())
}
