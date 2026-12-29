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

use crate::network::v2::network::crud::{
    assert_tags, create_network, entries, id_of, network_command,
};
use crate::network::v2::subnet::crud::create_subnet;
use crate::support::{Cleanup, run, run_fail, run_json, unique_name};
use serde_json::json;

#[test]
fn roundtrip() {
    let subnet = create_subnet();
    let name = unique_name();
    let fixed_ips = json!({"subnet_id": subnet.id, "ip_address": "192.0.2.10"}).to_string();
    let created = run_json(network_command(&[
        "port",
        "create",
        "--name",
        &name,
        "--network-id",
        &subnet.network.id,
        "--fixed-ips",
        &fixed_ips,
    ]));
    let id = id_of(&created);
    let id = id.as_str();
    let _cleanup = Cleanup::new(network_command(&["port", "delete", id]));

    let shown = run_json(network_command(&["port", "show", id]));
    assert_eq!(name.as_str(), shown["name"]);
    assert_eq!("192.0.2.10", shown["fixed_ips"][0]["ip_address"], "{shown}");
    run(network_command(&["port", "show", id]));

    let found = entries(network_command(&["port", "list", "--name", &name]));
    assert_eq!(1, found.len(), "{found:?}");
    assert_eq!(id, found[0]["id"]);

    let renamed = unique_name();
    let updated = run_json(network_command(&[
        "port",
        "set",
        id,
        "--name",
        &renamed,
        "--description",
        "changed",
    ]));
    assert_eq!(renamed.as_str(), updated["name"]);
    assert_eq!("changed", updated["description"]);
    run(network_command(&[
        "port",
        "set",
        id,
        "--description",
        "again",
    ]));

    run(network_command(&["port", "delete", id]));
    let error = run_fail(network_command(&["port", "show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}

#[test]
fn tags() {
    let network = create_network();
    let id = id_of(&run_json(network_command(&[
        "port",
        "create",
        "--network-id",
        &network.id,
    ])));
    let _cleanup = Cleanup::new(network_command(&["port", "delete", &id]));
    assert_tags("port", &id);
}
