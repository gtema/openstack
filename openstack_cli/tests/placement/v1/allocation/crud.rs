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
    use crate::placement::v1::fixtures::{
        json, ok, placement, resource_class, resource_provider, uuid,
    };
    use crate::support::Cleanup;

    /// Allocate from an own provider to a made up consumer and project.
    #[test]
    fn crud() {
        let class = resource_class();
        let provider = resource_provider();
        let (id, class) = (provider.id.as_str(), class.id.as_str());
        ok(&[
            "resource-provider",
            "inventory",
            "create",
            id,
            "--resource-class",
            class,
            "--total",
            "10",
        ]);
        let candidates = json(&[
            "allocation-candidate",
            "list110",
            "--resources",
            &format!("{class}:1"),
        ]);
        assert!(candidates.to_string().contains(id), "{candidates}");

        let (consumer, project, user) = (uuid(), uuid(), uuid());
        let _delete = Cleanup::new(placement(&["allocation", "delete", &consumer]));
        ok(&[
            "allocation",
            "set138",
            &consumer,
            "--allocations",
            &format!(r#"{id}={{"resources": {{"{class}": 3}}}}"#),
            "--project-id",
            &project,
            "--user-id",
            &user,
            "--consumer-type",
            "INSTANCE",
        ]);

        let shown = json(&["allocation", "show", &consumer]);
        assert_eq!(3, shown["allocations"][id]["resources"][class], "{shown}");
        let used = json(&["resource-provider", "allocation", "list", id]);
        assert!(used.to_string().contains(&consumer), "{used}");
        let usage = json(&["resource-provider", "usage", "get", id]);
        assert!(usage.to_string().contains(class), "{usage}");
        let usage = json(&["usage", "list19", "--project-id", &project]);
        assert!(usage.to_string().contains(class), "{usage}");

        ok(&["allocation", "delete", &consumer]);
        let used = json(&["resource-provider", "allocation", "list", id]);
        assert!(!used.to_string().contains(&consumer), "{used}");
    }
}
