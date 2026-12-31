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

mod aggregate;
mod assisted_volume_snapshot;
mod availability_zone;
mod console_auth_token;
mod extension;
mod fixtures;
mod flavor;
mod floating_ip;
mod floating_ips_bulk;
mod hypervisor;
mod instance_usage_audit_log;
mod keypair;
mod limit;
mod migration;
mod quota_class_set;
mod quota_set;
mod server;
mod server_external_event;
mod server_group;
mod service;
mod simple_tenant_usage;
mod version;

use assert_cmd::prelude::*;
use std::process::Command;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.arg("compute").arg("--help");
    cmd.assert().success();

    Ok(())
}
