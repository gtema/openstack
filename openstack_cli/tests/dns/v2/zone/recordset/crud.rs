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

use crate::dns::v2::zone::crud::{create_zone, dns_command, entries, id_of};
use crate::support::{run, run_json};

#[test]
fn roundtrip() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("dns");

    let zone = create_zone();
    let name = format!("www.{}", zone.name);
    let recordset = |args: &[&str]| {
        let mut command = dns_command(&["zone", "recordset"]);
        command.args(args).args(["--zone-id", &zone.id]);
        command
    };

    let id = id_of(&run_json(recordset(&[
        "create",
        "--name",
        &name,
        "--type",
        "a",
        "--records",
        "192.0.2.1",
    ])));

    let shown = run_json(recordset(&["show", &id]));
    assert_eq!(shown["name"], name.as_str(), "{shown}");
    assert_eq!(shown["type"], "A", "{shown}");

    let listed = entries(recordset(&["list"]));
    assert!(listed.iter().any(|item| id_of(item) == id), "{listed:?}");

    run(recordset(&[
        "set",
        &id,
        "--records",
        "192.0.2.2",
        "--records",
        "192.0.2.3",
        "--ttl",
        "1200",
    ]));
    let shown = run_json(recordset(&["show", &id]));
    assert_eq!(shown["ttl"], 1200, "{shown}");
    let records = shown["records"].to_string();
    assert!(records.contains("192.0.2.2"), "{records}");
    assert!(records.contains("192.0.2.3"), "{records}");
    assert!(!records.contains("192.0.2.1"), "{records}");

    // Recordsets of all zones of the project
    let listed = entries(dns_command(&["recordset", "list", "--name", &name]));
    assert_eq!(listed.len(), 1, "{listed:?}");
    assert_eq!(id_of(&listed[0]), id);
    let listed = entries(dns_command(&[
        "recordset",
        "list",
        "--name",
        &name,
        "--type",
        "A",
    ]));
    assert_eq!(listed.len(), 1, "{listed:?}");

    run(recordset(&["delete", &id]));

    Ok(())
}
