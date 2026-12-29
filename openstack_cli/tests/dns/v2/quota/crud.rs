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

use crate::dns::v2::zone::crud::{dns_command, id_of};
use crate::support::{Cleanup, osc_admin, run, run_json, unique_name};
use std::process::Command;

/// Command of the `osc dns quota` group run by the admin.
fn admin_quota(args: &[&str]) -> Command {
    let mut command = osc_admin();
    command.args(["dns", "quota"]).args(args);
    command
}

#[test]
fn current_project_quota() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("dns");

    let quota = run_json(dns_command(&["quota", "show", "--current-project"]));
    assert!(quota["zones"].is_i64(), "{quota}");

    Ok(())
}

/// The quota of the admin project is changed and reset to the default.
#[test]
fn set_and_delete() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("dns");

    let show = || run_json(admin_quota(&["show", "--current-project"]));
    let _cleanup = Cleanup::new(admin_quota(&["delete", "--current-project"]));

    let updated = run_json(admin_quota(&["set", "--current-project", "--zones", "17"]));
    assert_eq!(updated["zones"], 17, "{updated}");
    assert_eq!(show()["zones"], 17);

    run(admin_quota(&["delete", "--current-project"]));
    assert_ne!(show()["zones"], 17);

    Ok(())
}

#[test]
fn set_for_other_project() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("dns");

    let identity = |args: &[&str]| {
        let mut command = osc_admin();
        command.args(["identity", "project"]).args(args);
        command
    };
    let project = id_of(&run_json(identity(&["create", "--name", &unique_name()])));
    let _project = Cleanup::new(identity(&["delete", &project]));
    let _quota = Cleanup::new(admin_quota(&["delete", "--project-id", &project]));

    run(admin_quota(&[
        "set",
        "--project-id",
        &project,
        "--zones",
        "17",
        "--x-auth-all-projects",
        "true",
    ]));
    let shown = run_json(admin_quota(&[
        "show",
        "--project-id",
        &project,
        "--x-auth-all-projects",
        "true",
    ]));
    assert_eq!(shown["zones"], 17, "{shown}");

    Ok(())
}
