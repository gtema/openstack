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

use crate::support::{osc, run, run_json};
use std::process::Command;

fn limit_command() -> Command {
    let mut command = osc();
    command.args(["block-storage", "limit", "list"]);
    command
}

#[test]
fn absolute_limits() {
    let limits = run_json(limit_command());
    assert!(limits["absolute"].is_object(), "{limits}");
}

#[test]
fn table_output() {
    run(limit_command());
}
