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

use crate::support::*;
use assert_cmd::prelude::*;
use rand::distr::{Alphanumeric, SampleString};
use serde_json::Value;

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");

    let name = format!(
        "test-rust-{}",
        Alphanumeric.sample_string(&mut rand::rng(), 16)
    );

    let output = osc()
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
        let output = osc()
            .args(["key-manager", "secret", "show", &id, "-o", "json"])
            .output()?;
        assert!(output.status.success(), "show failed: {output:?}");
        let data: Value = serde_json::from_slice(&output.stdout)?;
        assert_eq!(data["name"].as_str(), Some(name.as_str()));

        let output = osc()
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
        Ok(())
    })();

    osc().args(["key-manager", "secret", "delete", &id]).ok()?;

    result
}

#[test]
fn payload_get() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");

    let mut create = osc();
    create.args(["key-manager", "secret", "create", "--name", &unique_name()]);
    create.args(["--payload", "super-secret"]);
    create.args(["--payload-content-type", "text/plain"]);
    let secret = run_json(create);
    let id = secret["secret_ref"]
        .as_str()
        .and_then(|x| x.rsplit('/').next())
        .expect("secret id is present");
    let mut delete = osc();
    delete.args(["key-manager", "secret", "delete", id]);
    let _cleanup = Cleanup::new(delete);

    let mut get = osc();
    get.args(["key-manager", "secret", "payload", "get", id]);
    assert_eq!(run(get).stdout, b"super-secret");

    Ok(())
}

#[test]
fn payload_get_missing_secret() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");

    let mut get = osc();
    get.args(["key-manager", "secret", "payload", "get"]);
    get.arg("00000000-0000-0000-0000-000000000000");
    assert!(run_fail(get).contains("404"));

    Ok(())
}
