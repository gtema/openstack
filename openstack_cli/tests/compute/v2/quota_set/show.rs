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

use crate::support::{osc, run_json};

#[test]
fn show_quota_of_own_project() {
    let mut command = osc();
    command.args(["auth", "show"]);
    let auth = run_json(command);
    let project_id = auth["token"]["project"]["id"]
        .as_str()
        .expect("token is project scoped");

    for action in ["show", "defaults", "details"] {
        let mut command = osc();
        command.args(["compute", "quota-set", action, project_id]);
        let quota = run_json(command);

        assert_eq!(quota["id"], project_id, "{action}: {quota}");
        assert!(!quota["instances"].is_null(), "{action}: {quota}");
    }
}
