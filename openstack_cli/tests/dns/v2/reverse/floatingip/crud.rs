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

use crate::dns::v2::zone::crud::{dns_command, entries, id_of};
use crate::support::{Cleanup, osc, run, run_json, unique_name};
use std::process::Command;

/// Command of the `osc network` group.
fn network_command(args: &[&str]) -> Command {
    let mut command = osc();
    command.arg("network").args(args);
    command
}

#[test]
fn ptr_record() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("dns");

    let external = entries(network_command(&["network", "list", "--name", "public"]));
    let Some(external) = external.first().map(id_of) else {
        return Ok(());
    };
    let floating_ip = id_of(&run_json(network_command(&[
        "floating-ip",
        "create",
        "--floating-network-id",
        &external,
    ])));
    let _cleanup = Cleanup::new(network_command(&["floating-ip", "delete", &floating_ip]));

    // The record is addressed by the region and the ID of the floating IP
    let region = std::env::var("OS_REGION_NAME").unwrap_or("RegionOne".into());
    let key = format!("{region}:{floating_ip}");
    let ptrdname = format!("{}.example.com.", unique_name().to_lowercase());
    let reverse = |args: &[&str]| {
        let mut command = dns_command(&["reverse", "floatingip"]);
        command.args(args);
        command
    };

    let updated = run_json(reverse(&["set", &key, "--ptrdname", &ptrdname]));
    assert_eq!(updated["ptrdname"], ptrdname.as_str(), "{updated}");

    let shown = run_json(reverse(&["show", &key]));
    assert_eq!(shown["ptrdname"], ptrdname.as_str(), "{shown}");

    let listed = entries(reverse(&["list"]));
    assert!(
        listed.iter().any(|item| item["id"] == key.as_str()),
        "{listed:?}"
    );

    run(reverse(&["set", &key, "--no-ptrdname"]));
    // The floating IP has no record anymore
    let listed = entries(reverse(&["list"]));
    assert!(
        !listed
            .iter()
            .any(|item| item["ptrdname"] == ptrdname.as_str()),
        "{listed:?}"
    );

    Ok(())
}
