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

use crate::support::{osc, run_fail, run_json, unique_name};
use std::process::Command;

fn type_command(args: &[&str]) -> Command {
    let mut command = osc();
    command.args(["block-storage", "type"]).args(args);
    command
}

#[test]
fn show() {
    let types = run_json(type_command(&["list"]));
    let listed = &types.as_array().expect("list returns an array")[0];
    let id = listed["id"].as_str().expect("volume type has an ID");

    let shown = run_json(type_command(&["show", id]));
    assert_eq!(listed["id"], shown["id"]);
    assert_eq!(listed["name"], shown["name"]);
}

#[test]
fn show_not_found() {
    let error = run_fail(type_command(&["show", &unique_name()]));
    assert!(error.contains("cannot be found"), "{error}");
}
