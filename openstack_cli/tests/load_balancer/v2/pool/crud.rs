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
    let name = unique_name();
    let mut create = lb(&["pool", "create", "--loadbalancer-id", &balancer.id]);
    create.args(["--protocol", "http", "--lb-algorithm", "round-robin"]);
    create.args(["--name", &name, "--type", "source-ip", "--wait"]);
    let created = run_json(create);
    let id = id_of(&created);
    assert_eq!(
        created["session_persistence"]["type"].as_str(),
        Some("SOURCE_IP"),
        "{created}"
    );
    balancer.wait_active();

    let shown = run_json(lb(&["pool", "show", &name]));
    assert_eq!(shown["id"].as_str(), Some(id.as_str()));
    let listed = run_json(lb(&["pool", "list", "--name", &name]));
    assert!(contains_id(&listed, &id), "{listed}");

    let updated = run_json(lb(&["pool", "set", &id, "--lb-algorithm", "source-ip"]));
    assert_eq!(updated["lb_algorithm"].as_str(), Some("SOURCE_IP"));
    balancer.wait_active();

    run(lb(&["pool", "delete", &id, "--wait"]));
    Ok(())
}
