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

use crate::support::{Cleanup, osc, run, run_fail, run_json, unique_name};
use serde_json::Value;
use std::process::Command;
use tempfile::NamedTempFile;

/// Image, removed on drop.
pub(crate) struct Image {
    pub(crate) id: String,
    pub(crate) name: String,
    /// Project owning the image.
    pub(crate) owner: String,
    _cleanup: Cleanup,
}

/// Arguments of the `osc image image` group.
pub(crate) fn image_args(mut command: Command, args: &[&str]) -> Command {
    command.args(["image", "image"]).args(args);
    command
}

fn image_command(args: &[&str]) -> Command {
    image_args(osc(), args)
}

/// Create an image without data. `cloud` builds the base command.
pub(crate) fn create_image(cloud: fn() -> Command) -> Image {
    let name = unique_name();
    let created = run_json(image_args(
        cloud(),
        &[
            "create",
            "--name",
            &name,
            "--container-format",
            "bare",
            "--disk-format",
            "raw",
        ],
    ));
    let field = |key: &str| {
        created[key]
            .as_str()
            .unwrap_or_else(|| panic!("image has no `{key}`: {created}"))
            .to_string()
    };
    let id = field("id");
    let cleanup = Cleanup::new(image_args(cloud(), &["delete", &id]));
    Image {
        owner: field("owner"),
        id,
        name,
        _cleanup: cleanup,
    }
}

fn show(id: &str) -> Value {
    run_json(image_command(&["show", id]))
}

#[test]
fn roundtrip() {
    let image = create_image(osc);
    let id = image.id.as_str();

    let shown = show(id);
    assert_eq!(image.name.as_str(), shown["name"]);
    assert_eq!("queued", shown["status"]);
    run(image_command(&["show", id]));

    let found = run_json(image_command(&["list", "--name", &image.name]));
    assert_eq!(1, found.as_array().map_or(0, Vec::len), "{found}");
    assert_eq!(id, found[0]["id"]);

    let renamed = unique_name();
    let updated = run_json(image_command(&[
        "set",
        id,
        "--name",
        &renamed,
        "--min-ram",
        "64",
        "--property",
        "test_property=changed",
    ]));
    assert_eq!(renamed.as_str(), updated["name"]);
    assert_eq!(64, updated["min_ram"]);
    assert_eq!("changed", show(id)["test_property"]);

    run(image_command(&["delete", id]));
    let error = run_fail(image_command(&["show", id]));
    assert!(error.contains("cannot be found"), "{error}");
}

#[test]
fn tags() {
    let image = create_image(osc);
    let id = image.id.as_str();

    run(image_command(&["tag", "add", id, "first"]));
    run(image_command(&["tag", "add", id, "second"]));
    let tags = show(id)["tags"].to_string();
    assert!(tags.contains("first"), "{tags}");
    assert!(tags.contains("second"), "{tags}");

    let found = run_json(image_command(&[
        "list",
        "--name",
        &image.name,
        "--tag",
        "first",
    ]));
    assert_eq!(id, found[0]["id"], "{found}");

    run(image_command(&["tag", "delete", id, "first"]));
    let tags = show(id)["tags"].to_string();
    assert!(!tags.contains("first"), "{tags}");
    assert!(tags.contains("second"), "{tags}");
}

#[test]
fn set_tags() {
    let image = create_image(osc);

    let updated = run_json(image_command(&[
        "set", &image.id, "--tags", "first", "--tags", "second",
    ]));
    let tags = updated["tags"].to_string();
    assert!(tags.contains("first"), "{tags}");
    assert!(tags.contains("second"), "{tags}");
}

#[test]
fn data_and_activation() {
    let image = create_image(osc);
    let id = image.id.as_str();
    let data = NamedTempFile::new().expect("temporary file");
    std::fs::write(data.path(), "image data").expect("write image data");
    let path = data.path().to_str().expect("UTF-8 path");

    run(image_command(&["upload", id, "--file", path]));
    let uploaded = show(id);
    assert_eq!("active", uploaded["status"]);
    assert_eq!(10, uploaded["size"]);

    run(image_command(&["deactivate", id]));
    assert_eq!("deactivated", show(id)["status"]);
    run_fail(image_command(&["download", id, "--file", "-"]));

    run(image_command(&["reactivate", id]));
    assert_eq!("active", show(id)["status"]);
    let output = run(image_command(&["download", id, "--file", "-"]));
    assert_eq!(b"image data".as_slice(), output.stdout.as_slice());
}
