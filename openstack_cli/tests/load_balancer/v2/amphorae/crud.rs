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
fn of_load_balancer() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("load-balancer");

    let balancer = load_balancer();
    let listed = run_json(lb_admin(&[
        "amphorae",
        "list",
        "--loadbalancer-id",
        &balancer.id,
    ]));
    let id = id_of(&listed[0]);

    let shown = run_json(lb_admin(&["amphorae", "show", &id]));
    assert_eq!(shown["id"].as_str(), Some(id.as_str()));
    run(lb_admin(&["amphorae", "config", &id]));
    run(lb_admin(&["amphorae", "failover", &id]));
    balancer.wait_active();
    Ok(())
}

#[test]
#[ignore = "the noop amphora driver reports no statistics"]
fn stats() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("load-balancer");

    let balancer = load_balancer();
    let listed = run_json(lb_admin(&[
        "amphorae",
        "list",
        "--loadbalancer-id",
        &balancer.id,
    ]));
    run(lb_admin(&["amphorae", "stats", &id_of(&listed[0])]));
    Ok(())
}
