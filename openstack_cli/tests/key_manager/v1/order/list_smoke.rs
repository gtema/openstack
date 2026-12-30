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

use crate::support::osc;
use assert_cmd::prelude::*;

#[test]
fn list_smoke() -> Result<(), Box<dyn std::error::Error>> {
    require_service!("key-manager");

    let mut cmd = osc();
    // The table output fails while any order is still being processed, as it
    // requires `secret_ref`, and the `crud` test creates orders in parallel.
    cmd.args(["key-manager", "order", "list", "-o", "json"]);
    cmd.assert().success();

    Ok(())
}
