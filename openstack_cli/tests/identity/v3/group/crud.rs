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
    use crate::identity::v3::fixtures::{contains_id, identity, json, ok};
    use crate::support::{Cleanup, run_fail, unique_name};

    #[test]
    fn crud() {
        let name = unique_name();
        let created = json(&["group", "create", "--name", &name, "--description", "first"]);
        let id = created["id"].as_str().expect("id");
        let _delete = Cleanup::new(identity(&["group", "delete", id]));

        let shown = json(&["group", "show", id]);
        assert_eq!(name.as_str(), shown["name"]);
        assert_eq!("first", shown["description"]);
        assert!(contains_id(&json(&["group", "list", "--name", &name]), id));

        let new_name = unique_name();
        ok(&[
            "group",
            "set",
            id,
            "--name",
            &new_name,
            "--description",
            "second",
        ]);
        let shown = json(&["group", "show", id]);
        assert_eq!(new_name.as_str(), shown["name"]);
        assert_eq!("second", shown["description"]);

        ok(&["group", "delete", id]);
        run_fail(identity(&["group", "show", id]));
    }
}
