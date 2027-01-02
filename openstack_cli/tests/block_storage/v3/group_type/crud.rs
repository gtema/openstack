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
    use crate::block_storage::v3::fixtures::{group_type, json, ok, volume};
    use crate::support::run_fail;

    #[test]
    fn crud() {
        let group_type = group_type();
        let id = group_type.id.as_str();

        ok(&["group-type", "set", id, "--description", "changed"]);
        let shown = json(&["group-type", "show", id]);
        assert_eq!(group_type.name.as_str(), shown["name"]);
        assert_eq!("changed", shown["description"]);
        // The list has only public types and no option to change that.
        json(&["group-type", "list"]);
    }

    #[test]
    fn group_specs() {
        let group_type = group_type();
        let id = group_type.id.as_str();

        ok(&[
            "group-type",
            "group-spec",
            "create",
            id,
            "--group-specs",
            "a=1",
        ]);
        let listed = json(&["group-type", "group-spec", "list", id]);
        assert!(listed.to_string().contains("\"a\""), "{listed}");
        ok(&[
            "group-type",
            "group-spec",
            "set",
            id,
            "a",
            "--property",
            "a=2",
        ]);
        let shown = json(&["group-type", "group-spec", "show", id, "a"]);
        assert!(shown.to_string().contains("\"2\""), "{shown}");
        ok(&["group-type", "group-spec", "delete", id, "a"]);
        run_fail(volume(&["group-type", "group-spec", "show", id, "a"]));
    }
}
