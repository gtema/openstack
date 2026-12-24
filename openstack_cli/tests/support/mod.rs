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

//! Helpers for the functional tests.

use assert_cmd::cargo::cargo_bin;
use rand::distr::{Alphanumeric, SampleString};
use serde_json::Value;
use std::process::{Command, Output};

/// Command of the CLI using the cloud selected by `OS_CLOUD`.
pub fn osc() -> Command {
    Command::new(cargo_bin!("osc"))
}

/// Command of the CLI using the admin cloud (`OSC_TEST_ADMIN_CLOUD`, default
/// `devstack-admin`).
pub fn osc_admin() -> Command {
    let cloud = std::env::var("OSC_TEST_ADMIN_CLOUD").unwrap_or("devstack-admin".into());
    let mut command = osc();
    command.args(["--os-cloud", &cloud]);
    command
}

/// Run the command and require it to succeed.
#[track_caller]
pub fn run(mut command: Command) -> Output {
    let output = command.output().expect("failed to execute osc");
    assert!(output.status.success(), "{command:?} failed: {output:?}");
    output
}

/// Run the command with the JSON output and return the parsed result.
#[track_caller]
pub fn run_json(mut command: Command) -> Value {
    command.args(["-o", "json"]);
    let output = run(command);
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|e| panic!("invalid JSON ({e}): {output:?}"))
}

/// Run the command, require it to fail and return what it wrote to stderr.
#[track_caller]
pub fn run_fail(mut command: Command) -> String {
    let output = command.output().expect("failed to execute osc");
    assert!(
        !output.status.success(),
        "{command:?} succeeded: {output:?}"
    );
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Name for a test resource which does not collide with other test runs.
pub fn unique_name() -> String {
    format!(
        "test-rust-{}",
        Alphanumeric.sample_string(&mut rand::rng(), 16)
    )
}

/// Runs the command when dropped, so that a resource is removed also when the
/// test fails.
pub struct Cleanup(Command);

impl Cleanup {
    pub fn new(command: Command) -> Self {
        Self(command)
    }
}

impl Drop for Cleanup {
    fn drop(&mut self) {
        match self.0.output() {
            Ok(output) if output.status.success() => {}
            other => eprintln!("cleanup {:?} failed: {other:?}", self.0),
        }
    }
}

/// Whether the cloud has the service. Services listed in
/// `OSC_TEST_REQUIRED_SERVICES` must be present.
#[track_caller]
pub fn has_service(service_type: &str) -> bool {
    let mut command = osc();
    command.args(["catalog", "list"]);
    let found = has_entry(&run_json(command), "type", service_type);
    let required = std::env::var("OSC_TEST_REQUIRED_SERVICES").unwrap_or_default();
    assert!(
        found || !is_listed(&required, service_type),
        "required service `{service_type}` is not in the catalog"
    );
    found
}

/// Whether the service has the API extension.
#[track_caller]
pub fn has_extension(service: &str, alias: &str) -> bool {
    let mut command = osc();
    command.args([service, "extension", "list"]);
    has_entry(&run_json(command), "alias", alias)
}

fn has_entry(list: &Value, key: &str, wanted: &str) -> bool {
    list.as_array()
        .expect("list returns an array")
        .iter()
        .any(|item| item[key].as_str() == Some(wanted))
}

fn is_listed(list: &str, wanted: &str) -> bool {
    list.split(',').any(|item| item.trim() == wanted)
}

/// Return from the test when the cloud does not have the service.
#[macro_export]
macro_rules! require_service {
    ($service_type:literal) => {
        if !$crate::support::has_service($service_type) {
            return Ok(());
        }
    };
}

/// Return from the test when the service does not have the API extension.
#[macro_export]
macro_rules! require_extension {
    ($service:literal, $alias:literal) => {
        if !$crate::support::has_extension($service, $alias) {
            return Ok(());
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn finds_entry_by_key() {
        let catalog = json!([{"type": "compute", "name": "nova"}]);
        assert!(has_entry(&catalog, "type", "compute"));
        assert!(!has_entry(&catalog, "type", "nova"));
    }

    #[test]
    fn required_services_list() {
        assert!(is_listed("compute, key-manager", "key-manager"));
        assert!(!is_listed("compute,key-manager", "key"));
        assert!(!is_listed("", "compute"));
    }
}
