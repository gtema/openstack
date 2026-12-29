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
    Network, assert_tags, create_network, entries, id_of, network_command,
};
use crate::support::{Cleanup, run, run_fail, run_json, unique_name};

/// Subnet with its network, removed on drop.
pub(crate) struct Subnet {
    pub(crate) id: String,
    pub(crate) name: String,
    _cleanup: Cleanup,
    // Dropped after the subnet
    pub(crate) network: Network,
}

/// Create a network with a subnet.
pub(crate) fn create_subnet() -> Subnet {
    let network = create_network();
    let name = unique_name();
    let id = id_of(&run_json(network_command(&[
        "subnet",
        "create",
        "--name",
        &name,
        "--network-id",
        &network.id,
        "--ip-version",
        "4",
        "--cidr",
        "192.0.2.0/24",
    ])));
    let cleanup = Cleanup::new(network_command(&["subnet", "delete", &id]));
    Subnet {
        id,
        name,
        _cleanup: cleanup,
        network,
    }
}

#[test]
fn roundtrip() {
    let subnet = create_subnet();
    let id = subnet.id.as_str();

    let shown = run_json(network_command(&["subnet", "show", id]));
    assert_eq!(subnet.name.as_str(), shown["name"]);
    assert_eq!(subnet.network.id.as_str(), shown["network_id"]);
    assert_eq!("192.0.2.0/24", shown["cidr"]);
    run(network_command(&["subnet", "show", id]));

    let found = entries(network_command(&[
        "subnet",
        "list",
        "--network-id",
        &subnet.network.id,
    ]));
    assert_eq!(1, found.len(), "{found:?}");
    assert_eq!(id, found[0]["id"]);

    let renamed = unique_name();
    let updated = run_json(network_command(&[
        "subnet",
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
        "subnet",
        "set",
        id,
        "--description",
        "again",
    ]));

    run(network_command(&["subnet", "delete", id]));
    let error = run_fail(network_command(&["subnet", "show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}

#[test]
fn tags() {
    let subnet = create_subnet();
    assert_tags("subnet", &subnet.id);
}
