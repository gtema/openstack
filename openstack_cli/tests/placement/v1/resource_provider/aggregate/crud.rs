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
    use crate::placement::v1::fixtures::{generation, json, ok, resource_provider, uuid};

    #[test]
    fn set_and_list() {
        let provider = resource_provider();
        let (id, first, second) = (provider.id.as_str(), uuid(), uuid());

        ok(&[
            "resource-provider",
            "aggregate",
            "set119",
            id,
            "--aggregates",
            &first,
            "--aggregates",
            &second,
            "--resource-provider-generation",
            &generation(id),
        ]);
        let listed = json(&["resource-provider", "aggregate", "list11", id]);
        assert!(listed.to_string().contains(&first), "{listed}");
        assert!(listed.to_string().contains(&second), "{listed}");
    }

    #[test]
    fn list_member_of() {
        let provider = resource_provider();
        let (id, aggregate) = (provider.id.as_str(), uuid());
        ok(&[
            "resource-provider",
            "aggregate",
            "set119",
            id,
            "--aggregates",
            &aggregate,
            "--resource-provider-generation",
            &generation(id),
        ]);
        let found = json(&["resource-provider", "list", "--member-of", &aggregate]);
        assert_eq!(id, found[0]["uuid"], "{found}");
    }
}
