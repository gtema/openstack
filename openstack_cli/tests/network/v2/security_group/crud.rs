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
use crate::support::{Cleanup, run, run_fail, run_json, unique_name};

/// Security group, removed on drop.
pub(crate) struct SecurityGroup {
    pub(crate) id: String,
    pub(crate) name: String,
    _cleanup: Cleanup,
}

/// Create a security group.
pub(crate) fn create_security_group() -> SecurityGroup {
    let name = unique_name();
    let id = id_of(&run_json(network_command(&[
        "security-group",
        "create",
        "--name",
        &name,
    ])));
    let cleanup = Cleanup::new(network_command(&["security-group", "delete", &id]));
    SecurityGroup {
        id,
        name,
        _cleanup: cleanup,
    }
}

#[test]
fn roundtrip() {
    let group = create_security_group();
    let id = group.id.as_str();

    let shown = run_json(network_command(&["security-group", "show", id]));
    assert_eq!(group.name.as_str(), shown["name"]);
    run(network_command(&["security-group", "show", id]));

    let found = entries(network_command(&[
        "security-group",
        "list",
        "--name",
        &group.name,
    ]));
    assert_eq!(1, found.len(), "{found:?}");
    assert_eq!(id, found[0]["id"]);

    let renamed = unique_name();
    let updated = run_json(network_command(&[
        "security-group",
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
        "security-group",
        "set",
        id,
        "--description",
        "again",
    ]));

    run(network_command(&["security-group", "delete", id]));
    let error = run_fail(network_command(&["security-group", "show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}

#[test]
fn tags() {
    let group = create_security_group();
    assert_tags("security-group", &group.id);
}
