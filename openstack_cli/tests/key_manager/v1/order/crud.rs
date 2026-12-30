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
use std::thread::sleep;
use std::time::{Duration, Instant};

fn order(action: &str) -> Command {
    let mut command = osc();
    command.args(["key-manager", "order", action]);
    command
}

/// Order of a symmetric key. `quote` wraps string values of `--meta`.
fn create_key_order(quote: &str) -> Command {
    let mut command = order("create");
    command.args(["--type", "key", "--meta", "bit_length=256"]);
    for (key, value) in [
        ("name", unique_name().as_str()),
        ("algorithm", "aes"),
        ("mode", "cbc"),
        ("payload_content_type", "application/octet-stream"),
    ] {
        command.args(["--meta", &format!("{key}={quote}{value}{quote}")]);
    }
    command
}

/// Wait until the order is processed, it cannot be deleted before.
fn wait_active(id: &str) -> Value {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let mut show = order("show");
        show.arg(id);
        let data = run_json(show);
        if data["status"].as_str() == Some("ACTIVE") {
            return data;
        }
        assert!(Instant::now() < deadline, "order is not ACTIVE: {data}");
        sleep(Duration::from_secs(1));
    }
}

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");

    let id = id_from_ref(&run_json(create_key_order("\"")), "order_ref");
    let mut delete = order("delete");
    delete.arg(&id);
    let order_cleanup = Cleanup::new(delete);

    let data = wait_active(&id);
    let mut delete = osc();
    delete.args(["key-manager", "secret", "delete"]);
    delete.arg(id_from_ref(&data, "secret_ref"));
    let _secret_cleanup = Cleanup::new(delete);

    let listed = run_json(order("list"));
    assert!(
        listed
            .as_array()
            .expect("list returns an array")
            .iter()
            .any(|item| item["order_ref"] == data["order_ref"]),
        "{listed}"
    );

    drop(order_cleanup);
    let mut show = order("show");
    show.arg(&id);
    assert!(run_fail(show).contains("404"));

    Ok(())
}

#[test]
#[ignore = "osc usability: `--meta` strings must be quoted as JSON"]
fn create_with_plain_strings() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");

    let id = id_from_ref(&run_json(create_key_order("")), "order_ref");
    let data = wait_active(&id);
    let mut delete = order("delete");
    delete.arg(&id);
    run(delete);
    let mut delete = osc();
    delete.args(["key-manager", "secret", "delete"]);
    delete.arg(id_from_ref(&data, "secret_ref"));
    run(delete);

    Ok(())
}
