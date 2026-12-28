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
use std::time::{Duration, Instant};

/// Server without networks, removed on drop.
struct Server {
    id: String,
    name: String,
    _cleanup: Cleanup,
}

fn server_command(args: &[&str]) -> std::process::Command {
    let mut command = osc();
    command.args(["compute", "server"]).args(args);
    command
}

fn cirros_image_id() -> String {
    let mut command = osc();
    command.args(["image", "image", "list"]);
    let images = run_json(command);
    images
        .as_array()
        .expect("list returns an array")
        .iter()
        .find(|x| x["name"].as_str().is_some_and(|n| n.starts_with("cirros")))
        .and_then(|x| x["id"].as_str())
        .expect("a cirros image")
        .to_string()
}

/// Create a server and wait until it is active.
fn create_server() -> Server {
    let name = unique_name();
    let image = cirros_image_id();
    let mut create = server_command(&["create294", "--name", &name]);
    create.args([
        "--flavor-ref",
        "1",
        "--image-ref",
        &image,
        "--none-networks",
    ]);
    create.args(["--metadata", "a=1", "--metadata", "b=2"]);
    create.args(["--tags", "t1", "--tags", "t2"]);
    let id = run_json(create)["id"]
        .as_str()
        .expect("server has an ID")
        .to_string();
    let cleanup = Cleanup::new(server_command(&["delete", &id, "--wait"]));

    let start = Instant::now();
    loop {
        let server = run_json(server_command(&["show", &id]));
        match server["status"].as_str() {
            Some("ACTIVE") => break,
            Some("ERROR") => panic!("server failed: {server}"),
            _ => assert!(
                start.elapsed() < Duration::from_secs(180),
                "server is not active: {server}"
            ),
        }
        std::thread::sleep(Duration::from_secs(2));
    }

    Server {
        id,
        name,
        _cleanup: cleanup,
    }
}

fn show(id: &str) -> Value {
    run_json(server_command(&["show", id]))
}

#[test]
fn roundtrip() {
    let server = create_server();
    let id = server.id.as_str();

    // Nested and repeated create arguments
    let data = show(id);
    assert_eq!(data["metadata"], json!({"a": "1", "b": "2"}));
    assert_eq!(show(&server.name)["id"], id);

    let filter = format!("^{}$", server.name);
    let list = run_json(server_command(&[
        "list", "--name", &filter, "--status", "ACTIVE",
    ]));
    assert_eq!(list.as_array().map(Vec::len), Some(1), "{list}");
    assert_eq!(list[0]["id"], id);

    // Metadata
    let data = run_json(server_command(&[
        "metadata",
        "create",
        id,
        "--metadata",
        "c=3",
    ]));
    assert_eq!(data, json!({"a": "1", "b": "2", "c": "3"}));
    run(server_command(&[
        "metadata", "set", "c", id, "--meta", "c=9",
    ]));
    let data = run_json(server_command(&["metadata", "show", "c", id]));
    assert_eq!(data, json!({"c": "9"}));
    run(server_command(&["metadata", "delete", "c", id]));
    let error = run_fail(server_command(&["metadata", "show", "c", id]));
    assert!(error.contains("404"), "{error}");

    // Tags
    let tags = run_json(server_command(&["tag", "list", id]));
    assert_eq!(tags, json!(["t1", "t2"]));
    run(server_command(&["tag", "add", "t3", id]));
    run(server_command(&["tag", "check", "t3", id]));
    run(server_command(&["tag", "delete", "t3", id]));
    let error = run_fail(server_command(&["tag", "check", "t3", id]));
    assert!(error.contains("404"), "{error}");

    // Update
    let name = unique_name();
    run_json(server_command(&["set294", id, "--name", &name]));
    assert_eq!(show(id)["name"], name);

    let actions = run_json(server_command(&["instance-action", "list", id]));
    let actions = actions.as_array().expect("list returns an array");
    assert!(actions.iter().any(|x| x["action"] == "create"));

    run(server_command(&["delete", id, "--wait"]));
    let error = run_fail(server_command(&["show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}

#[test]
fn metadata_list() {
    let server = create_server();

    run(server_command(&["metadata", "list", &server.id]));
}

#[test]
fn ip_list() {
    let server = create_server();

    run(server_command(&["ip", "list", &server.id]));
}

#[test]
fn interface_list() {
    let server = create_server();

    run(server_command(&["interface", "list", &server.id]));
}

#[test]
fn set_table_output() {
    let server = create_server();

    run(server_command(&[
        "set294",
        &server.id,
        "--description",
        "test",
    ]));
}

#[test]
fn create_wait() {
    let name = unique_name();
    let image = cirros_image_id();
    let mut create = server_command(&["create294", "--name", &name]);
    create.args([
        "--flavor-ref",
        "1",
        "--image-ref",
        &image,
        "--none-networks",
    ]);
    create.args(["--wait", "--wait-timeout", "120"]);
    create.args(["-o", "json"]);
    let output = create.output().expect("failed to execute osc");

    // The server exists also when waiting for it failed
    let filter = format!("^{name}$");
    let list = run_json(server_command(&["list", "--name", &filter]));
    let id = list[0]["id"].as_str().expect("server is created");
    let _cleanup = Cleanup::new(server_command(&["delete", id, "--wait"]));

    assert!(output.status.success(), "{output:?}");
}
