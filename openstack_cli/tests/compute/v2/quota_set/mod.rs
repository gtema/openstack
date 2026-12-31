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
use assert_cmd::prelude::*;
use std::process::Command;

mod crud;
mod defaults_20_autogen;
mod defaults_autogen;
mod delete_20_autogen;
mod delete_autogen;
mod details_20_autogen;
mod details_autogen;
// mod set_20_autogen;
// mod set_21_autogen;
mod set_236_autogen;
mod set_257_autogen;
mod show;
mod show_20_autogen;
mod show_autogen;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.arg("compute").arg("quota-set").arg("--help");
    cmd.assert().success();

    Ok(())
}
