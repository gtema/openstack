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

use crate::block_storage::v3::volume::crud::create_volume;
use crate::support::{Cleanup, osc, run, run_fail, run_json, unique_name};
use std::process::Command;

fn snapshot_command(args: &[&str]) -> Command {
    let mut command = osc();
    command.args(["block-storage", "snapshot"]).args(args);
    command
}

#[test]
fn roundtrip() {
    let volume = create_volume();
    let name = unique_name();
    let created = run_json(snapshot_command(&[
        "create",
        "--volume-id",
        &volume.id,
        "--name",
        &name,
        "--wait",
    ]));
    let id = created["id"].as_str().expect("snapshot has an ID");
    // Dropped before the volume, which cannot be removed while it has snapshots
    let _cleanup = Cleanup::new(snapshot_command(&["delete", id, "--wait"]));

    let shown = run_json(snapshot_command(&["show", id]));
    assert_eq!(name.as_str(), shown["name"]);
    assert_eq!("available", shown["status"]);
    assert_eq!(volume.id.as_str(), shown["volume_id"]);

    let listed = run_json(snapshot_command(&["list", "--volume-id", &volume.id]));
    assert_eq!(1, listed.as_array().map(Vec::len).unwrap_or_default());
    assert_eq!(id, listed[0]["id"]);

    let updated = run_json(snapshot_command(&["set", id, "--description", "changed"]));
    assert_eq!("changed", updated["description"]);

    run(snapshot_command(&["delete", id, "--wait"]));
    let error = run_fail(snapshot_command(&["show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}
