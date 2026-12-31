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

    let balancer = load_balancer();
    let shown = run_json(lb(&["loadbalancer", "show", &balancer.name]));
    assert_eq!(shown["id"].as_str(), Some(balancer.id.as_str()));

    let listed = run_json(lb(&["loadbalancer", "list", "--name", &balancer.name]));
    assert!(contains_id(&listed, &balancer.id), "{listed}");

    let updated = run_json(lb(&[
        "loadbalancer",
        "set",
        &balancer.name,
        "--description",
        "updated",
    ]));
    assert_eq!(updated["description"].as_str(), Some("updated"));
    balancer.wait_active();

    run(lb(&["loadbalancer", "stats", &balancer.id]));
    run(lb(&["loadbalancer", "status", &balancer.id]));
    Ok(())
}

#[test]
fn failover() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("load-balancer");

    let balancer = load_balancer();
    run(lb_admin(&["loadbalancer", "failover", &balancer.id]));
    balancer.wait_active();
    Ok(())
}

#[test]
fn delete_wait() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("load-balancer");

    let subnet = subnet();
    let mut create = lb(&["loadbalancer", "create", "--name", &unique_name()]);
    create.args(["--vip-subnet-id", &subnet.id, "--wait"]);
    let id = id_of(&run_json(create));
    run(lb(&["loadbalancer", "delete", &id, "--wait"]));
    run_fail(lb(&["loadbalancer", "show", &id]));
    Ok(())
}
