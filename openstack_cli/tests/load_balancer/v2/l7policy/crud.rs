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
    let listener = balancer.listener();
    let name = unique_name();
    let mut create = lb(&["l7policy", "create", "--listener-id", &listener]);
    create.args(["--action", "reject", "--name", &name]);
    let id = id_of(&run_json(create));
    balancer.wait_active();

    let shown = run_json(lb(&["l7policy", "show", &name]));
    assert_eq!(shown["id"].as_str(), Some(id.as_str()));
    let listed = run_json(lb(&["l7policy", "list", "--name", &name]));
    assert!(contains_id(&listed, &id), "{listed}");

    let updated = run_json(lb(&[
        "l7policy",
        "set",
        &id,
        "--action",
        "redirect-to-url",
        "--redirect-url",
        "http://example.com",
    ]));
    assert_eq!(updated["action"].as_str(), Some("REDIRECT_TO_URL"));
    balancer.wait_active();

    run(lb(&["l7policy", "delete", &id]));
    balancer.wait_active();
    Ok(())
}
