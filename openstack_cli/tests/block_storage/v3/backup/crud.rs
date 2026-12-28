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

fn backup_command(args: &[&str]) -> Command {
    let mut command = osc();
    command.args(["block-storage", "backup"]).args(args);
    command
}

#[test]
fn roundtrip() {
    let volume = create_volume();
    let name = unique_name();
    let created = run_json(backup_command(&[
        "create351",
        "--volume-id",
        &volume.id,
        "--name",
        &name,
        "--wait",
    ]));
    let id = created["id"].as_str().expect("backup has an ID");
    let _cleanup = Cleanup::new(backup_command(&["delete", id, "--wait"]));

    let shown = run_json(backup_command(&["show", id]));
    assert_eq!(name.as_str(), shown["name"]);
    assert_eq!("available", shown["status"]);
    assert_eq!(volume.id.as_str(), shown["volume_id"]);

    let listed = run_json(backup_command(&["list"]));
    assert!(
        listed
            .as_array()
            .is_some_and(|x| x.iter().any(|x| x["id"] == id)),
        "{listed}"
    );

    // The update response of the API has no description
    run_json(backup_command(&["set343", id, "--description", "changed"]));
    let shown = run_json(backup_command(&["show", id]));
    assert_eq!("changed", shown["description"]);

    run(backup_command(&["delete", id, "--wait"]));
    let error = run_fail(backup_command(&["show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}

#[test]
#[ignore = "the update response has only `id`, `name` and `links`, but the type requires `size`"]
fn set_table_output() {
    let volume = create_volume();
    let created = run_json(backup_command(&[
        "create351",
        "--volume-id",
        &volume.id,
        "--wait",
    ]));
    let id = created["id"].as_str().expect("backup has an ID");
    let _cleanup = Cleanup::new(backup_command(&["delete", id, "--wait"]));

    run(backup_command(&["set343", id, "--description", "changed"]));
}
