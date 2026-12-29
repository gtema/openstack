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

/// Network, removed on drop.
pub(crate) struct Network {
    pub(crate) id: String,
    pub(crate) name: String,
    _cleanup: Cleanup,
}

/// Command of the `osc network` group.
pub(crate) fn network_command(args: &[&str]) -> Command {
    let mut command = osc();
    command.arg("network").args(args);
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

/// Create a network.
pub(crate) fn create_network() -> Network {
    let name = unique_name();
    let id = id_of(&run_json(network_command(&[
        "network", "create", "--name", &name,
    ])));
    let cleanup = Cleanup::new(network_command(&["network", "delete", &id]));
    Network {
        id,
        name,
        _cleanup: cleanup,
    }
}

/// Add, check, list, delete and purge tags of a resource.
pub(crate) fn assert_tags(resource: &str, id: &str) {
    let tag = |args: &[&str]| {
        let mut command = network_command(&[resource, "tag"]);
        command.args(args);
        command
    };
    let tags = || run_json(tag(&["list", id]));

    run(tag(&["add", "first", id]));
    run(tag(&["add", "second", id]));
    run(tag(&["check", "first", id]));
    let listed = tags().to_string();
    assert!(listed.contains("first"), "{listed}");
    assert!(listed.contains("second"), "{listed}");

    run(tag(&["delete", "first", id]));
    run_fail(tag(&["check", "first", id]));
    let listed = tags().to_string();
    assert!(!listed.contains("first"), "{listed}");

    run(tag(&["purge", id]));
    let listed = tags().to_string();
    assert!(!listed.contains("second"), "{listed}");
}

#[test]
fn roundtrip() {
    let network = create_network();
    let id = network.id.as_str();

    let shown = run_json(network_command(&["network", "show", id]));
    assert_eq!(network.name.as_str(), shown["name"]);
    assert_eq!("ACTIVE", shown["status"]);
    run(network_command(&["network", "show", id]));

    let found = entries(network_command(&[
        "network",
        "list",
        "--name",
        &network.name,
    ]));
    assert_eq!(1, found.len(), "{found:?}");
    assert_eq!(id, found[0]["id"]);

    let renamed = unique_name();
    let updated = run_json(network_command(&[
        "network",
        "set",
        id,
        "--name",
        &renamed,
        "--description",
        "changed",
    ]));
    assert_eq!(renamed.as_str(), updated["name"]);
    assert_eq!("changed", updated["description"]);
    run(network_command(&[
        "network",
        "set",
        &renamed,
        "--description",
        "again",
    ]));

    run(network_command(&["network", "delete", id]));
    let error = run_fail(network_command(&["network", "show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}

#[test]
fn tags() {
    let network = create_network();
    assert_tags("network", &network.id);
}
