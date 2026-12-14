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

mod add_security_service_autogen;
mod add_security_service_check_autogen;
mod create_autogen;
mod delete_autogen;
mod list_autogen;
mod remove_security_service_autogen;
mod reset_status_autogen;
mod set_autogen;
mod share_network_subnet_create_check_autogen;
mod show_autogen;
mod subnet;
mod update_security_service_autogen;
mod update_security_service_check_autogen;

use assert_cmd::prelude::*;
use std::process::Command;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.args(["shared-file-system", "share-network", "--help"]);
    cmd.assert().success();

    Ok(())
}
