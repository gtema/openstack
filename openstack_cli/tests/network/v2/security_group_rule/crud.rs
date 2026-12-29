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

use crate::network::v2::network::crud::{entries, id_of, network_command};
use crate::network::v2::security_group::crud::create_security_group;
use crate::support::{Cleanup, run, run_fail, run_json};

#[test]
fn roundtrip() {
    let group = create_security_group();
    let created = run_json(network_command(&[
        "security-group-rule",
        "create",
        "--security-group-id",
        &group.id,
        "--direction",
        "ingress",
        "--protocol",
        "tcp",
        "--port-range-min",
        "22",
        "--port-range-max",
        "23",
        "--remote-ip-prefix",
        "192.0.2.0/24",
    ]));
    let id = id_of(&created);
    let id = id.as_str();
    let _cleanup = Cleanup::new(network_command(&["security-group-rule", "delete", id]));

    let shown = run_json(network_command(&["security-group-rule", "show", id]));
    assert_eq!("tcp", shown["protocol"]);
    assert_eq!(22, shown["port_range_min"]);
    assert_eq!(23, shown["port_range_max"]);
    run(network_command(&["security-group-rule", "show", id]));

    let found = entries(network_command(&[
        "security-group-rule",
        "list",
        "--security-group-id",
        &group.id,
        "--direction",
        "ingress",
    ]));
    assert_eq!(1, found.len(), "{found:?}");
    assert_eq!(id, found[0]["id"]);

    run(network_command(&["security-group-rule", "delete", id]));
    let error = run_fail(network_command(&["security-group-rule", "show", id]));
    assert!(error.contains("does not exist"), "{error}");
}
