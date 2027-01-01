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
    use crate::identity::v3::fixtures::{identity, json, ok, role};
    use crate::support::run_fail;
    use serde_json::Value;

    /// `role-inference list`. Keystone fails it with a 500 when a role of any
    /// rule is deleted meanwhile, which the tests running in parallel do.
    fn role_inferences() -> Value {
        let args = ["role-inference", "list"];
        for _ in 0..4 {
            let output = identity(&args)
                .args(["-o", "json"])
                .output()
                .expect("failed to execute osc");
            if output.status.success() {
                return serde_json::from_slice(&output.stdout).expect("invalid JSON");
            }
            let stderr = String::from_utf8_lossy(&output.stderr);
            if !stderr.contains("500 Internal Server Error") {
                break;
            }
        }
        json(&args)
    }

    #[test]
    fn crud() {
        let (prior, implied) = (role(), role());

        ok(&["role", "imply", "set", &implied.id, &prior.id]);
        ok(&["role", "imply", "show", &implied.id, &prior.id]);
        // The implication is not the other way around.
        run_fail(identity(&["role", "imply", "show", &prior.id, &implied.id]));
        let inferences = role_inferences();
        let inference = inferences
            .as_array()
            .expect("list returns an array")
            .iter()
            .find(|item| item["prior_role"]["id"] == prior.id.as_str())
            .expect("inference of the prior role");
        assert_eq!(implied.id.as_str(), inference["implies"][0]["id"]);

        ok(&["role", "imply", "delete", &implied.id, &prior.id]);
        run_fail(identity(&["role", "imply", "show", &implied.id, &prior.id]));
    }

    #[test]
    fn list() {
        let (prior, implied) = (role(), role());
        ok(&["role", "imply", "set", &implied.id, &prior.id]);

        let listed = json(&["role", "imply", "list", &prior.id]);
        assert!(listed.to_string().contains(&implied.id), "{listed}");
    }
}
