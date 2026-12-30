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

const URL: &str = "http://example.com/test-rust";

fn consumer(action: &str, container_id: &str) -> Command {
    let mut command = osc();
    command.args(["key-manager", "container", "consumer", action, container_id]);
    command
}

fn named_consumer(action: &str, container_id: &str) -> Command {
    let mut command = consumer(action, container_id);
    command.args(["--name", "test-rust-consumer", "--url", URL]);
    command
}

fn list(container_id: &str) -> Value {
    run_json(consumer("list", container_id))
}

#[test]
fn list_and_delete() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let container = container();

    // The consumer is registered, only printing the response fails (see the
    // `create` test), therefore the result is not checked here.
    named_consumer("create", &container.id).output()?;
    let consumers = list(&container.id);
    assert_eq!(consumers[0]["URL"].as_str(), Some(URL), "{consumers}");

    run(named_consumer("delete", &container.id));
    assert_eq!(list(&container.id), json!([]));

    Ok(())
}

#[test]
fn create() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let container = container();

    let data = run_json(named_consumer("create", &container.id));
    assert!(
        data["container_ref"]
            .as_str()
            .is_some_and(|x| x.ends_with(&container.id)),
        "{data}"
    );

    Ok(())
}
