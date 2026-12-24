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

mod admin {
    use crate::support::osc_admin;
    use assert_cmd::prelude::*;

    #[test]
    fn list() -> Result<(), Box<dyn std::error::Error>> {
        let mut cmd = osc_admin();

        cmd.arg("identity").arg("role-assignment").arg("list");
        cmd.assert().success();

        Ok(())
    }
}
