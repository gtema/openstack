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
use serde_json::Value;
use std::process::Command;

fn transport_key(action: &str) -> Command {
    let mut command = osc_admin();
    command.args(["key-manager", "transport-key", action]);
    command
}

/// `osc api` call of the transport key. Barbican refuses to show and delete it
/// with `Accept: application/json` (see the ignored tests).
fn api(id: &str, method: &str) -> Command {
    let mut command = osc_admin();
    command.args(["api", "key-manager", &format!("transport_keys/{id}")]);
    command.args(["-m", method, "-H", "accept=*/*"]);
    command
}

/// Transport key which is deleted when dropped.
fn create() -> (String, Cleanup) {
    let mut create = transport_key("create");
    create.args(["--plugin-name", &unique_name()]);
    create.args(["--transport-key", "test-rust-key"]);
    let id = id_from_ref(&run_json(create), "transport_key_ref");
    let cleanup = Cleanup::new(api(&id, "delete"));
    (id, cleanup)
}

#[test]
fn create_key() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let (id, _cleanup) = create();

    let data: Value = serde_json::from_slice(&run(api(&id, "get")).stdout)?;
    assert_eq!(
        data["transport_key"].as_str(),
        Some("test-rust-key"),
        "{data}"
    );

    Ok(())
}

#[test]
#[ignore = "Barbican answers 406 to `Accept: application/json`"]
fn show() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let (id, _cleanup) = create();

    let mut show = transport_key("show");
    show.arg(&id);
    run_json(show);

    Ok(())
}

#[test]
#[ignore = "osc bug: cannot parse the list, items are references under `transport_keys`"]
fn list() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let _transport_key = create();

    run_json(transport_key("list"));

    Ok(())
}

#[test]
#[ignore = "Barbican answers 406 to `Accept: application/json`"]
fn delete() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    let (id, _cleanup) = create();

    let mut delete = transport_key("delete");
    delete.arg(&id);
    run(delete);

    Ok(())
}
