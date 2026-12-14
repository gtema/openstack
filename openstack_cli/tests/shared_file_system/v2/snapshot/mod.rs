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

mod access_list;
mod allow_access_autogen;
mod create_autogen;
mod delete_autogen;
mod deny_access_autogen;
mod export_location;
mod force_delete_autogen;
mod list_20_autogen;
mod manage;
mod metadata;
mod os_force_delete_autogen;
mod os_reset_status_autogen;
mod reset_status_autogen;
mod set_autogen;
mod show_20_autogen;
mod unmanage_autogen;

use assert_cmd::prelude::*;
use std::process::Command;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.args(["shared-file-system", "snapshot", "--help"]);
    cmd.assert().success();

    Ok(())
}
