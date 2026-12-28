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

use crate::support::{osc, run, run_fail, run_json};

#[test]
fn show_by_name_and_id() {
    let mut by_id = osc();
    by_id.args(["compute", "flavor", "show", "1"]);
    let by_id = run_json(by_id);

    let mut by_name = osc();
    by_name.args(["compute", "flavor", "show"]);
    by_name.arg(by_id["name"].as_str().expect("flavor has a name"));

    assert_eq!(run_json(by_name), by_id);
}

#[test]
fn show_not_found() {
    let mut command = osc();
    command.args(["compute", "flavor", "show", "test-rust-missing"]);

    assert!(run_fail(command).contains("cannot be found"));
}

#[test]
fn pretty_json() {
    let mut command = osc();
    command.args(["compute", "flavor", "show", "1", "-o", "json", "--pretty"]);
    let output = String::from_utf8_lossy(&run(command).stdout).into_owned();

    assert!(output.lines().count() > 1, "{output}");
    assert!(serde_json::from_str::<serde_json::Value>(&output).is_ok());
}

#[test]
fn list_selected_fields() {
    let mut command = osc();
    command.args(["compute", "flavor", "list", "-f", "name", "-f", "ram"]);
    let output = String::from_utf8_lossy(&run(command).stdout).into_owned();
    let header = output.lines().nth(1).expect("table has a header");

    assert!(header.contains("name"), "{output}");
    assert!(header.contains("ram"), "{output}");
    assert!(!header.contains("vcpus"), "{output}");
}

#[test]
fn list_filter_and_pagination() {
    let mut command = osc();
    command.args(["compute", "flavor", "list", "--min-ram", "8192"]);
    let filtered = run_json(command);
    let filtered = filtered.as_array().expect("list returns an array");

    assert!(
        filtered
            .iter()
            .all(|x| x["ram"].as_u64().is_some_and(|ram| ram >= 8192))
    );

    let mut command = osc();
    command.args(["compute", "flavor", "list", "--page-size", "1"]);
    command.args(["--max-items", "2"]);
    let limited = run_json(command);

    assert_eq!(limited.as_array().map(Vec::len), Some(2));
}
