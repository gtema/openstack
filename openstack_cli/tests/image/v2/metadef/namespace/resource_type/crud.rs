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

use crate::image::v2::metadef::namespace::crud::{create_namespace, namespace_args};
use crate::support::{osc, osc_admin, run, run_json};
use std::process::Command;

const RESOURCE_TYPE: &str = "OS::Nova::Flavor";

fn association(cloud: Command, args: &[&str]) -> Command {
    let mut command = namespace_args(cloud, &["resource-type-association"]);
    command.args(args);
    command
}

#[test]
fn roundtrip() {
    let namespace = create_namespace();
    let name = namespace.name.as_str();
    let list = || run_json(association(osc(), &["list", name])).to_string();

    run(association(
        osc_admin(),
        &["create", name, "--name", RESOURCE_TYPE],
    ));
    let listed = list();
    assert!(listed.contains(RESOURCE_TYPE), "{listed}");

    run(association(osc_admin(), &["delete", name, RESOURCE_TYPE]));
    let listed = list();
    assert!(!listed.contains(RESOURCE_TYPE), "{listed}");
}

#[test]
fn create_output() {
    let namespace = create_namespace();

    let created = run_json(association(
        osc_admin(),
        &["create", &namespace.name, "--name", RESOURCE_TYPE],
    ));
    assert_eq!(RESOURCE_TYPE, created["name"]);
}
