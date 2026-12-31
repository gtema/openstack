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
        let created = json(&[
            "domain",
            "create",
            "--name",
            &name,
            "--description",
            "first",
        ]);
        let id = created["id"].as_str().expect("id");
        // A failed test must not leave the domain behind. The guards are dropped
        // in reverse order: disable, then delete.
        let _delete = Cleanup::new(identity(&["domain", "delete", id]));
        let _disable = Cleanup::new(identity(&["domain", "set", id, "--enabled", "false"]));

        let shown = json(&["domain", "show", id]);
        assert_eq!(name.as_str(), shown["name"]);
        assert_eq!("first", shown["description"]);
        assert_eq!(true, shown["enabled"]);
        assert!(contains_id(&json(&["domain", "list", "--name", &name]), id));

        ok(&["domain", "set", id, "--description", "second"]);
        let shown = json(&["domain", "show", id]);
        assert_eq!("second", shown["description"]);
        assert_eq!(name.as_str(), shown["name"]);

        ok(&["domain", "set", id, "--enabled", "false"]);
        assert_eq!(false, json(&["domain", "show", id])["enabled"]);
        ok(&["domain", "delete", id]);
        run_fail(identity(&["domain", "show", id]));
    }
}
