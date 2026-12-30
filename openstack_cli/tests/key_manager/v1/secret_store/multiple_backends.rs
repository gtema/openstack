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

/// Without multiple backends (the DevStack default) the server refuses these
/// calls and the CLI must show why.
#[test]
fn preferred_and_global_default() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");

    for resource in ["preferred", "global-default"] {
        let mut get = osc_admin();
        get.args(["key-manager", "secret-store", resource, "get"]);
        let output = get.output()?;
        assert!(
            output.status.success()
                || String::from_utf8_lossy(&output.stderr).contains("Multiple backends"),
            "{output:?}"
        );
    }

    Ok(())
}
