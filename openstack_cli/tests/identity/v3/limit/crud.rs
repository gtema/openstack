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
    use crate::identity::v3::fixtures::{contains_id, identity, json, ok, project, service};
    use crate::support::{Cleanup, run_fail};
    use serde_json::json as body;

    /// Registered limit and the project limit which overrides it. Both are of an
    /// own service, so no quota of a real service changes.
    #[test]
    fn crud() {
        let (service, project) = (service(), project());

        let registered = body!({
            "service_id": service.id, "resource_name": "widget", "default_limit": 5
        });
        let created = json(&[
            "registered-limit",
            "create",
            "--registered-limits",
            &registered.to_string(),
        ]);
        let registered_id = created[0]["id"].as_str().expect("id");
        let _registered = Cleanup::new(identity(&["registered-limit", "delete", registered_id]));

        ok(&[
            "registered-limit",
            "set",
            registered_id,
            "--default-limit",
            "7",
        ]);
        let shown = json(&["registered-limit", "show", registered_id]);
        assert_eq!(7, shown["default_limit"]);
        assert_eq!("widget", shown["resource_name"]);

        let limit = body!({
            "service_id": service.id, "project_id": project.id, "resource_name": "widget",
            "resource_limit": 3
        });
        let created = json(&["limit", "create", "--limits", &limit.to_string()]);
        let id = created[0]["id"].as_str().expect("id");
        let _limit = Cleanup::new(identity(&["limit", "delete", id]));

        ok(&["limit", "set", id, "--resource-limit", "4"]);
        assert_eq!(4, json(&["limit", "show", id])["resource_limit"]);
        assert!(contains_id(
            &json(&["limit", "list", "--project-id", &project.id]),
            id
        ));

        ok(&["limit", "delete", id]);
        run_fail(identity(&["limit", "show", id]));
    }
}
