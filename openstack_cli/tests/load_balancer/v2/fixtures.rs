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

//! Load balancer resources used by the tests.

use crate::support::*;
use serde_json::Value;
use std::process::Command;
use std::thread::sleep;
use std::time::{Duration, Instant};

pub fn lb(args: &[&str]) -> Command {
    let mut command = osc();
    command.arg("load-balancer").args(args);
    command
}

pub fn lb_admin(args: &[&str]) -> Command {
    let mut command = osc_admin();
    command.arg("load-balancer").args(args);
    command
}

pub fn id_of(data: &Value) -> String {
    data["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no `id`: {data}"))
        .to_string()
}

/// Whether the list has an item with the ID.
pub fn contains_id(list: &Value, id: &str) -> bool {
    list.as_array()
        .is_some_and(|items| items.iter().any(|item| item["id"].as_str() == Some(id)))
}

/// Network with a subnet which are deleted when dropped.
pub struct Subnet {
    pub id: String,
    // Fields are dropped in declaration order: subnet before its network.
    _subnet: Cleanup,
    _network: Cleanup,
}

pub fn subnet() -> Subnet {
    let mut create = osc();
    create.args(["network", "network", "create", "--name", &unique_name()]);
    let network_id = id_of(&run_json(create));
    let mut delete = osc();
    delete.args(["network", "network", "delete", &network_id]);
    let network = Cleanup::new(delete);

    let mut create = osc();
    create.args(["network", "subnet", "create", "--name", &unique_name()]);
    create.args(["--network-id", &network_id, "--ip-version", "4"]);
    create.args(["--cidr", "192.168.213.0/24"]);
    let id = id_of(&run_json(create));
    let mut delete = osc();
    delete.args(["network", "subnet", "delete", &id]);
    Subnet {
        id,
        _subnet: Cleanup::new(delete),
        _network: network,
    }
}

/// Load balancer which is deleted with all its children when dropped.
pub struct LoadBalancer {
    pub id: String,
    pub name: String,
    pub subnet_id: String,
    // Fields are dropped in declaration order: load balancer before subnet.
    _cleanup: Cleanup,
    _subnet: Subnet,
}

pub fn load_balancer() -> LoadBalancer {
    let subnet = subnet();
    let name = unique_name();
    let mut create = lb(&["loadbalancer", "create", "--name", &name]);
    create.args(["--vip-subnet-id", &subnet.id, "--wait"]);
    let id = id_of(&run_json(create));
    LoadBalancer {
        _cleanup: Cleanup::new(lb(&[
            "loadbalancer",
            "delete",
            &id,
            "--cascade",
            "true",
            "--wait",
        ])),
        id,
        name,
        subnet_id: subnet.id.clone(),
        _subnet: subnet,
    }
}

impl LoadBalancer {
    /// Wait until the load balancer accepts changes again.
    pub fn wait_active(&self) {
        let deadline = Instant::now() + Duration::from_secs(120);
        loop {
            let data = run_json(lb(&["loadbalancer", "show", &self.id]));
            if data["provisioning_status"].as_str() == Some("ACTIVE") {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "load balancer is not ACTIVE: {data}"
            );
            sleep(Duration::from_secs(1));
        }
    }

    /// ID of a new HTTP listener.
    pub fn listener(&self) -> String {
        let mut create = lb(&["listener", "create", "--loadbalancer-id", &self.id]);
        create.args(["--protocol", "http", "--protocol-port", "80", "--wait"]);
        let id = id_of(&run_json(create));
        self.wait_active();
        id
    }

    /// ID of a new HTTP pool.
    pub fn pool(&self) -> String {
        let mut create = lb(&["pool", "create", "--loadbalancer-id", &self.id]);
        create.args([
            "--protocol",
            "http",
            "--lb-algorithm",
            "round-robin",
            "--wait",
        ]);
        let id = id_of(&run_json(create));
        self.wait_active();
        id
    }
}
