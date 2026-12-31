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

mod auth;
mod fixtures;
// mod catalog;
mod catalog;
mod credential;
mod domain;
mod ec2token;
mod endpoint;
mod group;
mod limit;
mod os_ep_filter;
mod os_federation;
mod os_inherit;
mod os_oauth1;
mod os_oauth2;
mod os_revoke;
mod os_simple_cert;
mod os_trust;
mod policy;
mod project;
mod region;
mod registered_limit;
mod role;
mod role_assignment;
mod role_inference;
mod s3token;
mod service;
mod system;
mod token;
mod user;
mod version;

use assert_cmd::prelude::*;
use std::process::Command;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.arg("identity").arg("--help");
    cmd.assert().success();

    Ok(())
}
