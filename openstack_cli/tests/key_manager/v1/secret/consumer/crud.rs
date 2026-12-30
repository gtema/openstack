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

fn consumer(action: &str, secret_id: &str) -> Command {
    let mut command = osc();
    command.args(["key-manager", "secret", "consumer", action, secret_id]);
    command
}

fn consumer_of_server(action: &str, secret_id: &str) -> Command {
    let mut command = consumer(action, secret_id);
    command.args(["--service", "compute", "--resource-type", "server"]);
    command.args(["--resource-id", "test-rust-resource"]);
    command
}

fn list(secret_id: &str) -> Value {
    run_json(consumer("list", secret_id))
}

#[test]
fn list_and_delete() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let secret = secret();

    run(consumer_of_server("create", &secret.id));
    let consumers = list(&secret.id);
    assert_eq!(
        consumers[0]["resource_id"].as_str(),
        Some("test-rust-resource"),
        "{consumers}"
    );

    run(consumer_of_server("delete", &secret.id));
    assert_eq!(list(&secret.id), json!([]));

    Ok(())
}

#[test]
#[ignore = "osc bug: expects `consumers` in the response, the server returns the secret"]
fn create() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let secret = secret();

    let data = run_json(consumer_of_server("create", &secret.id));
    assert!(!data.is_null(), "nothing is returned");

    Ok(())
}
