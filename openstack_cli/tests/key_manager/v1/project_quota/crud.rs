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

use crate::support::*;
use rand::distr::{Alphanumeric, SampleString};
use serde_json::{Value, json};
use std::process::Command;

fn project_quota(action: &str, project_id: &str) -> Command {
    let mut command = osc_admin();
    command.args(["key-manager", "project-quota", action]);
    command.args(["--project-id", project_id]);
    command
}

fn show(project_id: &str) -> Value {
    run_json(project_quota("show", project_id))
}

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");
    // Quotas can be set for any project ID, a random one affects nobody.
    let project_id = Alphanumeric
        .sample_string(&mut rand::rng(), 32)
        .to_lowercase();

    let mut set = project_quota("set", &project_id);
    set.args(["--secrets", "100", "--containers", "50"]);
    run(set);
    let cleanup = Cleanup::new(project_quota("delete", &project_id));

    let data = show(&project_id);
    assert_eq!(data["secrets"], json!(100), "{data}");
    assert_eq!(data["containers"], json!(50), "{data}");

    let mut list = osc_admin();
    list.args(["key-manager", "project-quota", "list"]);
    let list = run_json(list);
    assert!(
        list.as_array()
            .expect("list returns an array")
            .iter()
            .any(|item| item["project_id"].as_str() == Some(project_id.as_str())),
        "{list}"
    );

    drop(cleanup);
    assert!(run_fail(project_quota("show", &project_id)).contains("404"));

    Ok(())
}
