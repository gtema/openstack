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

use crate::network::v2::network::crud::{assert_tags, entries, id_of, network_command};
use crate::network::v2::subnet::crud::create_subnet;
use crate::support::{Cleanup, run, run_fail, run_json, unique_name};
use serde_json::json;

/// Router, removed on drop.
struct Router {
    id: String,
    name: String,
    _cleanup: Cleanup,
}

fn create_router() -> Router {
    let name = unique_name();
    let id = id_of(&run_json(network_command(&[
        "router", "create", "--name", &name,
    ])));
    let cleanup = Cleanup::new(network_command(&["router", "delete", &id]));
    Router {
        id,
        name,
        _cleanup: cleanup,
    }
}

#[test]
fn roundtrip() {
    let router = create_router();
    let id = router.id.as_str();

    let shown = run_json(network_command(&["router", "show", id]));
    assert_eq!(router.name.as_str(), shown["name"]);
    run(network_command(&["router", "show", id]));

    let found = entries(network_command(&["router", "list", "--name", &router.name]));
    assert_eq!(1, found.len(), "{found:?}");
    assert_eq!(id, found[0]["id"]);

    let renamed = unique_name();
    let updated = run_json(network_command(&[
        "router",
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
        "router",
        "set",
        id,
        "--description",
        "again",
    ]));

    run(network_command(&["router", "delete", id]));
    let error = run_fail(network_command(&["router", "show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}

#[test]
fn interface_and_extraroute() {
    let subnet = create_subnet();
    let router = create_router();
    let id = router.id.as_str();
    let interface =
        |action: &str| network_command(&["router", action, id, "--subnet-id", &subnet.id]);

    let added = run_json(interface("add-router-interface"));
    // Removed before the router and the subnet
    let _cleanup = Cleanup::new(interface("remove-router-interface"));
    assert_eq!(subnet.id.as_str(), added["subnet_id"], "{added}");
    let ports = entries(network_command(&["port", "list", "--device-id", id]));
    assert_eq!(1, ports.len(), "{ports:?}");

    let route = json!({"destination": "198.51.100.0/24", "nexthop": "192.0.2.20"}).to_string();
    run(network_command(&[
        "router",
        "add-extraroute",
        id,
        "--routes",
        &route,
    ]));
    let shown = run_json(network_command(&["router", "show", id]));
    assert_eq!(
        "198.51.100.0/24", shown["routes"][0]["destination"],
        "{shown}"
    );
    run(network_command(&[
        "router",
        "remove-extraroute",
        id,
        "--routes",
        &route,
    ]));
    let shown = run_json(network_command(&["router", "show", id]));
    assert_eq!(json!([]), shown["routes"], "{shown}");

    run(interface("remove-router-interface"));
    let ports = entries(network_command(&["port", "list", "--device-id", id]));
    assert!(ports.is_empty(), "{ports:?}");
    // The interface is removed already, so add it again for the cleanup
    run(interface("add-router-interface"));
}

#[test]
fn tags() {
    let router = create_router();
    assert_tags("router", &router.id);
}
