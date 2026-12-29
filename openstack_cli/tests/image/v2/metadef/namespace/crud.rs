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

//! Metadata definitions are changed by the admin and read by the user.

use crate::support::{Cleanup, osc, osc_admin, run, run_fail, run_json, unique_name};
use serde_json::Value;
use std::process::Command;

/// Metadata definition namespace, removed on drop.
pub(crate) struct Namespace {
    pub(crate) name: String,
    _cleanup: Cleanup,
}

/// Arguments of the `osc image metadef namespace` group.
pub(crate) fn namespace_args(mut command: Command, args: &[&str]) -> Command {
    command.args(["image", "metadef", "namespace"]).args(args);
    command
}

fn admin(args: &[&str]) -> Command {
    namespace_args(osc_admin(), args)
}

fn user(args: &[&str]) -> Command {
    namespace_args(osc(), args)
}

/// Create a public namespace.
pub(crate) fn create_namespace() -> Namespace {
    let name = unique_name();
    run(admin(&[
        "create",
        "--namespace",
        &name,
        "--visibility",
        "public",
    ]));
    let cleanup = Cleanup::new(admin(&["delete", &name]));
    Namespace {
        name,
        _cleanup: cleanup,
    }
}

/// Values of the `name` field of the list entries.
#[track_caller]
fn names(list: Value) -> Vec<String> {
    list.as_array()
        .expect("list returns an array")
        .iter()
        .map(|item| item["name"].as_str().unwrap_or_default().to_string())
        .collect()
}

#[test]
fn roundtrip() {
    let namespace = create_namespace();
    let name = namespace.name.as_str();

    let updated = run_json(admin(&[
        "set",
        name,
        "--namespace",
        name,
        "--visibility",
        "public",
        "--description",
        "changed",
    ]));
    assert_eq!("changed", updated["description"]);

    let shown = run_json(user(&["show", name]));
    assert_eq!("changed", shown["description"]);
    let listed = run_json(user(&["list"])).to_string();
    assert!(listed.contains(name), "{listed}");

    run(admin(&["delete", name]));
    run_fail(user(&["show", name]));
}

#[test]
fn objects() {
    let namespace = create_namespace();
    let name = namespace.name.as_str();
    let list = || names(run_json(user(&["object", "list", name])));

    run(admin(&["object", "create", name, "--name", "first"]));
    run(admin(&[
        "object",
        "set",
        name,
        "first",
        "--name",
        "first",
        "--description",
        "changed",
    ]));
    let shown = run_json(user(&["object", "show", name, "first"]));
    assert_eq!("changed", shown["description"]);
    assert_eq!(vec!["first"], list());

    run(admin(&["object", "delete", name, "first"]));
    run_fail(user(&["object", "show", name, "first"]));

    run(admin(&["object", "create", name, "--name", "second"]));
    run(admin(&["object", "purge", name]));
    assert!(list().is_empty());
}

#[test]
fn properties() {
    let namespace = create_namespace();
    let name = namespace.name.as_str();
    let create = |property: &str| {
        run(admin(&[
            "property", "create", name, "--name", property, "--title", "title", "--type", "string",
        ]));
    };
    // The list is a map of the properties by their name.
    let list = || run_json(user(&["property", "list", name]));

    create("first");
    run(admin(&[
        "property", "set", name, "first", "--name", "first", "--title", "changed", "--type",
        "string",
    ]));
    let shown = run_json(user(&["property", "show", name, "first"]));
    assert_eq!("changed", shown["title"]);
    assert_eq!("changed", list()["first"]["title"]);

    run(admin(&["property", "delete", name, "first"]));
    run_fail(user(&["property", "show", name, "first"]));

    create("second");
    run(admin(&["property", "purge", name]));
    let listed = list().to_string();
    assert!(!listed.contains("second"), "{listed}");
}

#[test]
fn tags() {
    let namespace = create_namespace();
    let name = namespace.name.as_str();
    let list = || names(run_json(user(&["tag", "list", name])));

    run(admin(&["tag", "create", name, "first"]));
    run(admin(&["tag", "set", name, "first", "--name", "renamed"]));
    run(user(&["tag", "show", name, "renamed"]));
    assert_eq!(vec!["renamed"], list());

    run(admin(&["tag", "delete", name, "renamed"]));
    run_fail(user(&["tag", "show", name, "renamed"]));

    run(admin(&["tag", "create", name, "second"]));
    run(admin(&["tag", "purge", name]));
    assert!(list().is_empty());
}
