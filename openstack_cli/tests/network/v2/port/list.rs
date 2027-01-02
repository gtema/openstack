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

use crate::support::{osc, run};

/// Neutron fails `port list` of a member with a 500 when a network is deleted
/// meanwhile, which the tests running in parallel do.
#[test]
fn port_list() {
    let command = || {
        let mut cmd = osc();
        cmd.args(["network", "port", "list"]);
        cmd
    };
    for _ in 0..4 {
        let output = command().output().expect("failed to execute osc");
        if output.status.success() {
            return;
        }
        let stderr = String::from_utf8_lossy(&output.stderr);
        if !stderr.contains("500 Internal Server Error") {
            break;
        }
    }
    run(command());
}
