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
    let pool = balancer.pool();
    let name = unique_name();
    let mut create = lb(&["pool", "member", "create", &pool]);
    create.args(["--address", "192.168.213.10", "--protocol-port", "80"]);
    create.args(["--subnet-id", &balancer.subnet_id, "--name", &name]);
    let id = id_of(&run_json(create));
    balancer.wait_active();

    let shown = run_json(lb(&["pool", "member", "show", &name, &pool]));
    assert_eq!(shown["id"].as_str(), Some(id.as_str()));
    let listed = run_json(lb(&["pool", "member", "list", &pool]));
    assert!(contains_id(&listed, &id), "{listed}");

    run(lb(&["pool", "member", "delete", &id, &pool]));
    balancer.wait_active();
    Ok(())
}

#[test]
fn set() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("load-balancer");

    let balancer = load_balancer();
    let pool = balancer.pool();
    let mut create = lb(&["pool", "member", "create", &pool]);
    create.args(["--address", "192.168.213.10", "--protocol-port", "80"]);
    let id = id_of(&run_json(create));
    balancer.wait_active();

    let updated = run_json(lb(&["pool", "member", "set", &id, &pool, "--weight", "5"]));
    assert_eq!(updated["weight"].as_i64(), Some(5));
    Ok(())
}
