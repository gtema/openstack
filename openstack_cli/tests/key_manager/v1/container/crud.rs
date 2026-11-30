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

use assert_cmd::prelude::*;
use rand::distr::{Alphanumeric, SampleString};
use serde_json::Value;
use std::process::Command;

use crate::skip_without_service;

fn id_from_ref(data: &Value, key: &str) -> String {
    data[key]
        .as_str()
        .unwrap_or_else(|| panic!("{key} is present"))
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .expect("id is present")
        .to_string()
}

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    skip_without_service!("key-manager");

    let suffix = Alphanumeric.sample_string(&mut rand::rng(), 16);
    let secret_name = format!("test-rust-{suffix}");
    let container_name = format!("test-rust-c-{suffix}");

    let output = Command::cargo_bin("osc")?
        .args([
            "key-manager",
            "secret",
            "create",
            "--name",
            &secret_name,
            "--payload",
            "super-secret",
            "--payload-content-type",
            "text/plain",
            "-o",
            "json",
        ])
        .output()
        .expect("failed to create secret");
    assert!(output.status.success(), "secret create failed: {output:?}");
    let data: Value = serde_json::from_slice(&output.stdout)?;
    let secret_ref = data["secret_ref"].as_str().expect("secret_ref").to_string();
    let secret_id = id_from_ref(&data, "secret_ref");

    let container_id = {
        let secret_refs = serde_json::json!({"name": "pass", "secret_ref": secret_ref}).to_string();
        let output = Command::cargo_bin("osc")?
            .args([
                "key-manager",
                "container",
                "create",
                "--name",
                &container_name,
                "--type",
                "generic",
                "--secret-refs",
                &secret_refs,
                "-o",
                "json",
            ])
            .output()
            .expect("failed to create container");
        if !output.status.success() {
            Command::cargo_bin("osc")?
                .args(["key-manager", "secret", "delete", &secret_id])
                .ok()?;
            panic!("container create failed: {output:?}");
        }
        let data: Value = serde_json::from_slice(&output.stdout)?;
        id_from_ref(&data, "container_ref")
    };

    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let output = Command::cargo_bin("osc")?
            .args([
                "key-manager",
                "container",
                "show",
                &container_id,
                "-o",
                "json",
            ])
            .output()?;
        assert!(output.status.success(), "show failed: {output:?}");
        let data: Value = serde_json::from_slice(&output.stdout)?;
        assert_eq!(data["name"].as_str(), Some(container_name.as_str()));

        let output = Command::cargo_bin("osc")?
            .args([
                "key-manager",
                "container",
                "list",
                "--name",
                &container_name,
                "-o",
                "json",
            ])
            .output()?;
        assert!(output.status.success(), "list failed: {output:?}");
        let data: Value = serde_json::from_slice(&output.stdout)?;
        assert!(
            data.as_array()
                .expect("list returns array")
                .iter()
                .any(|c| c["name"].as_str() == Some(container_name.as_str())),
            "created container is present in the list"
        );
        Ok(())
    })();

    Command::cargo_bin("osc")?
        .args(["key-manager", "container", "delete", &container_id])
        .ok()?;
    Command::cargo_bin("osc")?
        .args(["key-manager", "secret", "delete", &secret_id])
        .ok()?;

    result
}
