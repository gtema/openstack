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

fn metadata(action: &str, args: &[&str]) -> Command {
    let mut command = osc();
    command.args(["key-manager", "secret", "metadata", action]);
    command.args(args);
    command
}

fn list(secret_id: &str) -> Value {
    run_json(metadata("list", &[secret_id]))
}

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let secret = secret();
    let id = secret.id.as_str();

    run(metadata(
        "replace",
        &[id, "--metadata", "a=1", "--metadata", "b=2"],
    ));
    assert_eq!(list(id), json!({"a": "1", "b": "2"}));

    run(metadata("create", &[id, "--key", "c", "--value", "3"]));
    let item = run_json(metadata("show", &["c", id]));
    assert_eq!(item["value"].as_str(), Some("3"));

    run(metadata("delete", &["a", id]));
    assert_eq!(list(id), json!({"b": "2", "c": "3"}));

    Ok(())
}

#[test]
#[ignore = "osc bug: fails with \"`key_` must be initialized\""]
fn set() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let secret = secret();
    let id = secret.id.as_str();

    run(metadata("create", &[id, "--key", "c", "--value", "3"]));
    run(metadata("set", &["c", id, "--key", "c", "--value", "4"]));
    assert_eq!(list(id), json!({"c": "4"}));

    Ok(())
}
