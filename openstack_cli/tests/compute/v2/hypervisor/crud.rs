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
    use crate::compute::v2::fixtures::{find, json};

    #[test]
    fn list_and_show() {
        let list = json(&["hypervisor", "list21"]);
        let hypervisor = &list[0];
        // Numeric below microversion 2.53
        let id = hypervisor["id"].to_string();
        let id = id.trim_matches('"');
        let name = hypervisor["hypervisor_hostname"].as_str().expect("name");

        let shown = json(&["hypervisor", "show21", id]);
        assert_eq!(name, shown["hypervisor_hostname"]);

        let found = json(&[
            "hypervisor",
            "list21",
            "--hypervisor-hostname-pattern",
            name,
        ]);
        assert!(
            find(&found, "hypervisor_hostname", name).is_some(),
            "{found}"
        );
    }
}
