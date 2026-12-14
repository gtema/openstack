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

mod access_list_autogen;
mod allow_access_autogen;
mod create_20_autogen;
mod delete_autogen;
mod deny_access_autogen;
mod export_location;
mod extend_264_autogen;
mod extend_27_autogen;
mod force_delete_27_autogen;
mod instance;
mod list_20_autogen;
mod manage;
mod metadata;
mod migration_cancel_222_autogen;
mod migration_complete_222_autogen;
mod migration_get_progress_222_autogen;
mod migration_start_229_autogen;
mod os_access_list_autogen;
mod os_allow_access_autogen;
mod os_deny_access_autogen;
mod os_extend_20_autogen;
mod os_force_delete_20_autogen;
mod os_reset_status_20_autogen;
mod os_shrink_20_autogen;
mod reset_status_27_autogen;
mod reset_task_state_222_autogen;
mod restore_269_autogen;
mod revert_227_autogen;
mod set_autogen;
mod show_autogen;
mod shrink_27_autogen;
mod soft_delete_269_autogen;
mod unmanage_27_autogen;

use assert_cmd::prelude::*;
use std::process::Command;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.args(["shared-file-system", "share", "--help"]);
    cmd.assert().success();

    Ok(())
}
