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

use crate::support::*;
use serde_json::Value;

/// Resource ID, the last segment of a Barbican reference.
pub fn id_from_ref(data: &Value, key: &str) -> String {
    data[key]
        .as_str()
        .and_then(|x| x.trim_end_matches('/').rsplit('/').next())
        .unwrap_or_else(|| panic!("`{key}` is not a reference: {data}"))
        .to_string()
}

/// Secret which is deleted when dropped.
pub struct Secret {
    pub id: String,
    pub secret_ref: String,
    _cleanup: Cleanup,
}

pub fn secret() -> Secret {
    let mut create = osc();
    create.args(["key-manager", "secret", "create", "--name", &unique_name()]);
    create.args(["--payload", "super-secret"]);
    create.args(["--payload-content-type", "text/plain"]);
    let data = run_json(create);
    let id = id_from_ref(&data, "secret_ref");
    let mut delete = osc();
    delete.args(["key-manager", "secret", "delete", &id]);
    Secret {
        secret_ref: data["secret_ref"].as_str().unwrap_or_default().to_string(),
        id,
        _cleanup: Cleanup::new(delete),
    }
}

/// Generic container which is deleted when dropped.
pub struct Container {
    pub id: String,
    _cleanup: Cleanup,
}

pub fn container() -> Container {
    let mut create = osc();
    create.args([
        "key-manager",
        "container",
        "create",
        "--name",
        &unique_name(),
    ]);
    create.args(["--type", "generic"]);
    let id = id_from_ref(&run_json(create), "container_ref");
    let mut delete = osc();
    delete.args(["key-manager", "container", "delete", &id]);
    Container {
        id,
        _cleanup: Cleanup::new(delete),
    }
}
