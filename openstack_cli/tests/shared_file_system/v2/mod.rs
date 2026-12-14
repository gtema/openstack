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

mod availability_zone;
mod extension;
mod limit;
mod message;
mod quota_class_set;
mod quota_set;
mod resource_lock;
mod scheduler_stat;
mod security_service;
mod service;
mod share;
mod share_access_rule;
mod share_backup;
mod share_group;
mod share_group_snapshot;
mod share_group_type;
mod share_instance;
mod share_manage;
mod share_network;
mod share_replica;
mod share_server;
mod share_transfer;
mod share_unmanage;
mod snapshot;
mod snapshot_instance;
mod r#type;
mod version;

use assert_cmd::prelude::*;
use std::process::Command;

#[test]
fn help() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = Command::cargo_bin("osc")?;

    cmd.args(["shared-file-system", "--help"]);
    cmd.assert().success();

    Ok(())
}
