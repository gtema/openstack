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
    let mut create = lb(&["listener", "create", "--loadbalancer-id", &balancer.id]);
    create.args(["--protocol", "http", "--protocol-port", "8080"]);
    create.args(["--name", &name, "--insert-headers", "X-Forwarded-For=true"]);
    create.arg("--wait");
    let created = run_json(create);
    let id = id_of(&created);
    assert_eq!(created["protocol"].as_str(), Some("HTTP"), "{created}");
    balancer.wait_active();

    let shown = run_json(lb(&["listener", "show", &name]));
    assert_eq!(shown["id"].as_str(), Some(id.as_str()));
    let listed = run_json(lb(&["listener", "list", "--name", &name]));
    assert!(contains_id(&listed, &id), "{listed}");

    let updated = run_json(lb(&["listener", "set", &id, "--connection-limit", "7"]));
    assert_eq!(updated["connection_limit"].as_i64(), Some(7));
    balancer.wait_active();

    run(lb(&["listener", "stats", &id]));
    run(lb(&["listener", "delete", &id, "--wait"]));
    Ok(())
}
