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

fn show(container_id: &str) -> Value {
    let mut command = osc();
    command.args(["key-manager", "container", "show", container_id]);
    run_json(command)
}

fn member(action: &str, container_id: &str, secret_ref: &str) -> Command {
    let mut command = osc();
    command.args(["key-manager", "container", "secret", action, container_id]);
    command.args(["--name", "test-rust-member", "--secret-ref", secret_ref]);
    command
}

#[test]
fn add_and_remove() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let secret = secret();
    let container = container();

    run(member("create", &container.id, &secret.secret_ref));
    assert_eq!(
        show(&container.id)["secret_refs"],
        json!([{"name": "test-rust-member", "secret_ref": secret.secret_ref}])
    );

    run(member("delete", &container.id, &secret.secret_ref));
    assert_eq!(show(&container.id)["secret_refs"], json!([]));

    Ok(())
}
