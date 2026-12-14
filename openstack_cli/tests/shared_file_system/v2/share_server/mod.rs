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

mod delete_autogen;
mod details;
mod list_autogen;
mod manage;
mod migration_cancel_autogen;
mod migration_check_autogen;
mod migration_complete_autogen;
mod migration_get_progress_autogen;
mod migration_start_autogen;
mod reset_status_autogen;
mod reset_task_state_autogen;
mod show_autogen;
mod unmanage_autogen;

use assert_cmd::prelude::*;
use std::process::Command;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.args(["shared-file-system", "share-server", "--help"]);
    cmd.assert().success();

    Ok(())
}
