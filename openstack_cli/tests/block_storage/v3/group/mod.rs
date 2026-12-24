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

mod create_313_autogen;
mod create_from_src_314_autogen;
mod delete_313_autogen;
mod disable_replication_338_autogen;
mod enable_replication_338_autogen;
mod failover_replication_338_autogen;
mod list_313_autogen;
mod list_autogen;
mod list_replication_targets_338_autogen;
mod reset_status_320_autogen;
mod set_313_autogen;
mod show_313_autogen;
mod show_autogen;

use assert_cmd::prelude::*;
use std::process::Command;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.arg("block-storage").arg("group").arg("--help");
    cmd.assert().success();

    Ok(())
}
