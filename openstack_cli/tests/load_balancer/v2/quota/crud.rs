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

use crate::load_balancer::v2::fixtures::*;
use crate::support::*;

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("load-balancer");

    let mut create = osc_admin();
    create.args(["identity", "project", "create", "--name", &unique_name()]);
    let project = id_of(&run_json(create));
    let mut delete = osc_admin();
    delete.args(["identity", "project", "delete", &project]);
    let _project_cleanup = Cleanup::new(delete);

    run(lb_admin(&[
        "quota",
        "set",
        "--project-id",
        &project,
        "--load-balancer",
        "3",
    ]));
    let shown = run_json(lb_admin(&["quota", "show", "--project-id", &project]));
    let limit = shown
        .get("loadbalancer")
        .filter(|x| !x.is_null())
        .unwrap_or(&shown["load_balancer"]);
    assert_eq!(limit.as_i64(), Some(3), "{shown}");
    run(lb_admin(&["quota", "list"]));
    run(lb_admin(&["quota", "delete", "--project-id", &project]));
    Ok(())
}

#[test]
fn show_current_project() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("load-balancer");

    run(lb(&["quota", "show", "--current-project"]));
    Ok(())
}
