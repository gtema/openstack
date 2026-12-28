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
use serde_json::{Value, json};
use std::process::Command;
use std::time::{Duration, Instant};

/// Volume of 1 GiB, removed on drop.
pub(crate) struct Volume {
    pub(crate) id: String,
    pub(crate) name: String,
    _cleanup: Cleanup,
}

fn volume_command(args: &[&str]) -> Command {
    let mut command = osc();
    command.args(["block-storage", "volume"]).args(args);
    command
}

fn metadata_command(args: &[&str]) -> Command {
    let mut command = volume_command(&["metadata"]);
    command.args(args);
    command
}

/// Wait until the volume is available with the given size.
fn wait_available(id: &str, size: u64) {
    let start = Instant::now();
    loop {
        let volume = run_json(volume_command(&["show", id]));
        if volume["status"] == "available" && volume["size"] == size {
            break;
        }
        assert!(
            volume["status"] != "error" && start.elapsed() < Duration::from_secs(120),
            "volume is not available with size {size}: {volume}"
        );
        std::thread::sleep(Duration::from_secs(2));
    }
}

/// Create a volume and wait until it is available.
pub(crate) fn create_volume() -> Volume {
    let name = unique_name();
    let mut create = volume_command(&["create353", "--name", &name, "--size", "1"]);
    create.args(["--metadata", "a=1", "--metadata", "b=2"]);
    let id = run_json(create)["id"]
        .as_str()
        .expect("volume has an ID")
        .to_string();
    let cleanup = Cleanup::new(volume_command(&["delete", &id, "--wait"]));
    wait_available(&id, 1);
    Volume {
        id,
        name,
        _cleanup: cleanup,
    }
}

/// Volumes of the list with the given name.
fn list_by_name(name: &str) -> Vec<Value> {
    run_json(volume_command(&["list", "--name", name]))
        .as_array()
        .expect("list returns an array")
        .clone()
}

#[test]
fn roundtrip() {
    let volume = create_volume();
    let id = volume.id.as_str();

    let shown = run_json(volume_command(&["show", id]));
    assert_eq!(volume.name, shown["name"].as_str().unwrap_or_default());
    assert_eq!("available", shown["status"]);
    assert_eq!(1, shown["size"]);

    let found = list_by_name(&volume.name);
    assert_eq!(1, found.len(), "{found:?}");
    assert_eq!(id, found[0]["id"]);

    let renamed = unique_name();
    let updated = run_json(volume_command(&[
        "set353",
        id,
        "--name",
        &renamed,
        "--description",
        "changed",
    ]));
    assert_eq!(renamed.as_str(), updated["name"]);
    assert_eq!("changed", updated["description"]);

    run(volume_command(&["extend", id, "--new-size", "2"]));
    wait_available(id, 2);

    run(volume_command(&["delete", id, "--wait"]));
    let error = run_fail(volume_command(&["show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}

#[test]
fn metadata() {
    let volume = create_volume();
    let id = volume.id.as_str();

    let listed = run_json(metadata_command(&["list", id]));
    assert_eq!("1", listed["a"], "{listed}");
    assert_eq!("2", listed["b"], "{listed}");

    run(metadata_command(&["create", id, "--metadata", "c=3"]));
    run(metadata_command(&["set", "c", id, "--meta", "c=4"]));
    let shown = run_json(metadata_command(&["show", "c", id]));
    assert_eq!(json!("4"), shown["c"], "{shown}");

    run(metadata_command(&["delete", "c", id]));
    let listed = run_json(metadata_command(&["list", id]));
    assert!(listed.get("c").is_none(), "{listed}");
}

#[test]
#[ignore = "--wait expects the status `ACTIVE`, but a volume becomes `available`"]
fn create_wait() {
    let name = unique_name();
    let mut create = volume_command(&["create353", "--name", &name, "--size", "1"]);
    create.args(["--wait", "--wait-timeout", "60", "-o", "json"]);
    let output = create.output().expect("failed to execute osc");
    // The volume exists also when waiting failed
    let _cleanup: Vec<Cleanup> = list_by_name(&name)
        .iter()
        .filter_map(|x| x["id"].as_str())
        .map(|id| Cleanup::new(volume_command(&["delete", id, "--wait"])))
        .collect();
    assert!(output.status.success(), "{output:?}");
}
