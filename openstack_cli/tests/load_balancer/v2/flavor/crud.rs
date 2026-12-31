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
fn roundtrip_with_profile() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("load-balancer");

    let profile_name = unique_name();
    let mut create = lb_admin(&["flavor-profile", "create", "--name", &profile_name]);
    create.args(["--provider-name", "amphora"]);
    create.args(["--flavor-data", r#"{"loadbalancer_topology": "SINGLE"}"#]);
    let profile = id_of(&run_json(create));
    let _profile_cleanup = Cleanup::new(lb_admin(&["flavor-profile", "delete", &profile]));

    let shown = run_json(lb_admin(&["flavor-profile", "show", &profile_name]));
    assert_eq!(shown["id"].as_str(), Some(profile.as_str()));
    let listed = run_json(lb_admin(&["flavor-profile", "list"]));
    assert!(contains_id(&listed, &profile), "{listed}");
    let renamed = unique_name();
    let updated = run_json(lb_admin(&[
        "flavor-profile",
        "set",
        &profile,
        "--name",
        &renamed,
    ]));
    assert_eq!(updated["name"].as_str(), Some(renamed.as_str()));

    let name = unique_name();
    let mut create = lb_admin(&["flavor", "create", "--name", &name]);
    create.args(["--flavor-profile-id", &profile]);
    let id = id_of(&run_json(create));
    let flavor_cleanup = Cleanup::new(lb_admin(&["flavor", "delete", &id]));

    let shown = run_json(lb(&["flavor", "show", &name]));
    assert_eq!(shown["id"].as_str(), Some(id.as_str()));
    let listed = run_json(lb(&["flavor", "list"]));
    assert!(contains_id(&listed, &id), "{listed}");
    let updated = run_json(lb_admin(&[
        "flavor",
        "set",
        &id,
        "--description",
        "updated",
    ]));
    assert_eq!(updated["description"].as_str(), Some("updated"));

    drop(flavor_cleanup);
    run_fail(lb(&["flavor", "show", &id]));
    Ok(())
}
