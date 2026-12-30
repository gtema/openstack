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

use crate::key_manager::v1::fixtures::*;
use crate::support::*;
use serde_json::{Value, json};
use std::process::Command;

fn acl(action: &str, id: &str) -> Command {
    let mut command = osc();
    command.args(["key-manager", "container", "acl", action, id]);
    command
}

fn get(id: &str) -> Value {
    run_json(acl("get", id))
}

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let container = container();
    let id = container.id.as_str();

    let mut set = acl("set", id);
    set.args(["--users", "test-rust-user-1", "--users", "test-rust-user-2"]);
    set.args(["--project-access", "false"]);
    run(set);
    let data = get(id);
    assert_eq!(data["project-access"], json!(false), "{data}");
    assert_eq!(
        data["users"],
        json!(["test-rust-user-1", "test-rust-user-2"]),
        "{data}"
    );

    run(acl("delete", id));
    assert_eq!(get(id), json!({"project-access": true}));

    Ok(())
}
