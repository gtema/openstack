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
    let mut create = lb(&["healthmonitor", "create", "--pool-id", &pool]);
    create.args(["--type", "http", "--delay", "10", "--timeout", "5"]);
    create.args(["--max-retries", "3"]);
    create.args(["--name", &name, "--wait"]);
    let id = id_of(&run_json(create));
    balancer.wait_active();

    let shown = run_json(lb(&["healthmonitor", "show", &name]));
    assert_eq!(shown["id"].as_str(), Some(id.as_str()));
    let listed = run_json(lb(&["healthmonitor", "list", "--name", &name]));
    assert!(contains_id(&listed, &id), "{listed}");

    let updated = run_json(lb(&["healthmonitor", "set", &id, "--delay", "20"]));
    assert_eq!(updated["delay"].as_i64(), Some(20));
    balancer.wait_active();

    run(lb(&["healthmonitor", "delete", &id, "--wait"]));
    Ok(())
}

#[test]
fn http_version() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("load-balancer");

    let balancer = load_balancer();
    let pool = balancer.pool();
    let mut create = lb(&["healthmonitor", "create", "--pool-id", &pool]);
    create.args(["--type", "http", "--delay", "10", "--timeout", "5"]);
    create.args(["--max-retries", "3", "--http-version", "1.1", "--wait"]);
    let created = run_json(create);
    assert_eq!(created["http_version"].as_f64(), Some(1.1), "{created}");
    Ok(())
}
