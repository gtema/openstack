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

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    skip_without_service!("key-manager");

    let name = format!(
        "test-rust-{}",
        Alphanumeric.sample_string(&mut rand::rng(), 16)
    );

    let output = Command::cargo_bin("osc")?
        .args([
            "key-manager",
            "secret",
            "create",
            "--name",
            &name,
            "--payload",
            "super-secret",
            "--payload-content-type",
            "text/plain",
            "-o",
            "json",
        ])
        .output()
        .expect("failed to create secret");
    assert!(output.status.success(), "create failed: {output:?}");
    let data: Value = serde_json::from_slice(&output.stdout)?;
    let secret_ref = data["secret_ref"].as_str().expect("secret_ref is present");
    let id = secret_ref
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .expect("secret id is present")
        .to_string();

    // Run the remaining steps, but always delete the secret afterwards.
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        let output = Command::cargo_bin("osc")?
            .args(["key-manager", "secret", "show", &id, "-o", "json"])
            .output()?;
        assert!(output.status.success(), "show failed: {output:?}");
        let data: Value = serde_json::from_slice(&output.stdout)?;
        assert_eq!(data["name"].as_str(), Some(name.as_str()));

        let output = Command::cargo_bin("osc")?
            .args([
                "key-manager",
                "secret",
                "list",
                "--name",
                &name,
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
                .any(|s| s["name"].as_str() == Some(name.as_str())),
            "created secret is present in the list"
        );

        Command::cargo_bin("osc")?
            .args(["key-manager", "secret", "payload", "get", &id])
            .ok()?;
        Ok(())
    })();

    Command::cargo_bin("osc")?
        .args(["key-manager", "secret", "delete", &id])
        .ok()?;

    result
}
