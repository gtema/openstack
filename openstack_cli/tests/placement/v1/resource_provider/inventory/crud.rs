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
        generation, json, ok, placement, resource_class, resource_provider,
    };
    use crate::support::run_fail;

    #[test]
    fn crud() {
        let class = resource_class();
        let provider = resource_provider();
        let (id, class) = (provider.id.as_str(), class.id.as_str());
        let inventory =
            |action: &'static str| ["resource-provider", "inventory", action, class, id];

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
        assert_eq!(10, json(&inventory("show"))["total"]);

        ok(&[
            "resource-provider",
            "inventory",
            "set",
            class,
            id,
            "--total",
            "20",
            "--reserved",
            "2",
            "--max-unit",
            "8",
            "--allocation-ratio",
            "1.1",
            "--resource-provider-generation",
            &generation(id),
        ]);
        let shown = json(&inventory("show"));
        assert_eq!(20, shown["total"]);
        assert_eq!(2, shown["reserved"]);
        assert_eq!(8, shown["max_unit"]);
        assert_eq!(1.1, shown["allocation_ratio"]);

        ok(&inventory("delete"));
        run_fail(placement(&inventory("show")));
    }

    #[test]
    fn replace_and_purge() {
        let class = resource_class();
        let provider = resource_provider();
        let (id, class) = (provider.id.as_str(), class.id.as_str());

        ok(&[
            "resource-provider",
            "inventory",
            "replace",
            id,
            "--inventories",
            &format!(r#"{class}={{"total": 5}}"#),
            "--resource-provider-generation",
            &generation(id),
        ]);
        let shown = json(&["resource-provider", "inventory", "show", class, id]);
        assert_eq!(5, shown["total"]);

        ok(&["resource-provider", "inventory", "purge15", id]);
        run_fail(placement(&[
            "resource-provider",
            "inventory",
            "show",
            class,
            id,
        ]));
    }

    #[test]
    fn list() {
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
        let listed = json(&["resource-provider", "inventory", "list", id]);
        assert!(listed.to_string().contains(class), "{listed}");
    }
}
