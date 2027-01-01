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
    use crate::placement::v1::fixtures::{json, ok, placement, resource_provider, uuid};
    use crate::support::{Cleanup, run_fail, unique_name};

    #[test]
    fn crud() {
        let (name, id) = (unique_name(), uuid());
        ok(&[
            "resource-provider",
            "create114",
            "--name",
            &name,
            "--uuid",
            &id,
        ]);
        let _delete = Cleanup::new(placement(&["resource-provider", "delete", &id]));

        let shown = json(&["resource-provider", "show", &id]);
        assert_eq!(name.as_str(), shown["name"]);
        assert_eq!(id.as_str(), shown["uuid"]);
        let found = json(&["resource-provider", "list", "--name", &name]);
        assert_eq!(id.as_str(), found[0]["uuid"], "{found}");

        let new_name = unique_name();
        ok(&["resource-provider", "set114", &id, "--name", &new_name]);
        let shown = json(&["resource-provider", "show", &id]);
        assert_eq!(new_name.as_str(), shown["name"]);

        ok(&["resource-provider", "delete", &id]);
        run_fail(placement(&["resource-provider", "show", &id]));
    }

    #[test]
    fn child() {
        let parent = resource_provider();
        let id = uuid();
        ok(&[
            "resource-provider",
            "create114",
            "--name",
            &unique_name(),
            "--uuid",
            &id,
            "--parent-provider-uuid",
            &parent.id,
        ]);
        let _delete = Cleanup::new(placement(&["resource-provider", "delete", &id]));

        // `show` does not return the parent, but the API refuses to delete a
        // provider which has a child.
        run_fail(placement(&["resource-provider", "delete", &parent.id]));
    }

    #[test]
    fn list_in_tree() {
        let provider = resource_provider();
        let tree = json(&["resource-provider", "list", "--in-tree", &provider.id]);
        assert_eq!(provider.id.as_str(), tree[0]["uuid"], "{tree}");
    }

    #[test]
    fn microversion_1_0() {
        let (name, id) = (unique_name(), uuid());
        ok(&[
            "resource-provider",
            "create10",
            "--name",
            &name,
            "--uuid",
            &id,
        ]);
        let _delete = Cleanup::new(placement(&["resource-provider", "delete", &id]));

        let new_name = unique_name();
        ok(&["resource-provider", "set10", &id, "--name", &new_name]);
        let shown = json(&["resource-provider", "show", &id]);
        assert_eq!(new_name.as_str(), shown["name"]);
    }

    #[test]
    fn set_prints_provider() {
        let provider = resource_provider();
        for command in ["set10", "set114"] {
            let name = unique_name();
            let updated = json(&["resource-provider", command, &provider.id, "--name", &name]);
            assert_eq!(name.as_str(), updated["name"]);
        }
    }
}
