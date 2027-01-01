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
    use crate::placement::v1::fixtures::{custom_trait, generation, json, ok, resource_provider};

    #[test]
    fn set_and_delete() {
        let wanted = custom_trait();
        let provider = resource_provider();
        let id = provider.id.as_str();

        ok(&[
            "resource-provider",
            "trait",
            "set16",
            id,
            "--traits",
            &wanted.id,
            "--resource-provider-generation",
            &generation(id),
        ]);
        let listed = json(&["resource-provider", "trait", "list16", id]);
        assert!(listed.to_string().contains(&wanted.id), "{listed}");
        ok(&["resource-provider", "trait", "delete16", id]);
        let listed = json(&["resource-provider", "trait", "list16", id]);
        assert!(!listed.to_string().contains(&wanted.id), "{listed}");
    }

    #[test]
    fn list_required() {
        let wanted = custom_trait();
        let provider = resource_provider();
        let id = provider.id.as_str();
        ok(&[
            "resource-provider",
            "trait",
            "set16",
            id,
            "--traits",
            &wanted.id,
            "--resource-provider-generation",
            &generation(id),
        ]);
        let found = json(&["resource-provider", "list", "--required", &wanted.id]);
        assert_eq!(id, found[0]["uuid"], "{found}");
    }
}
