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

use crate::image::v2::image::crud::{create_image, image_args};
use crate::support::{osc, osc_admin, run, run_fail, run_json};
use std::process::Command;

/// ID of a project which does not need to exist, Glance does not check it.
const OTHER_PROJECT: &str = "0123456789abcdef0123456789abcdef";

fn member_command(cloud: Command, args: &[&str]) -> Command {
    let mut command = image_args(cloud, &["member"]);
    command.args(args);
    command
}

#[test]
fn roundtrip() {
    let image = create_image(osc);
    let id = image.id.as_str();

    let created = run_json(member_command(
        osc(),
        &["create", id, "--member", OTHER_PROJECT],
    ));
    assert_eq!("pending", created["status"]);

    let members = run_json(member_command(osc(), &["list", id]));
    assert_eq!(OTHER_PROJECT, members[0]["member_id"], "{members}");
    let shown = run_json(member_command(osc(), &["show", id, OTHER_PROJECT]));
    assert_eq!(id, shown["image_id"]);

    run(member_command(osc(), &["delete", id, OTHER_PROJECT]));
    run_fail(member_command(osc(), &["show", id, OTHER_PROJECT]));
}

#[test]
fn accept_shared_image() {
    // Only the member project may accept, so the image is shared with the
    // project of the user.
    let project = create_image(osc).owner.clone();
    let image = create_image(osc_admin);
    let id = image.id.as_str();

    run(member_command(
        osc_admin(),
        &["create", id, "--member", &project],
    ));
    let updated = run_json(member_command(
        osc(),
        &["set", id, &project, "--status", "accepted"],
    ));
    assert_eq!("accepted", updated["status"]);

    let found = run_json(image_args(osc(), &["list", "--name", &image.name]));
    assert_eq!(id, found[0]["id"], "{found}");
}
