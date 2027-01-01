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
    use crate::identity::v3::fixtures::{contains_id, group, identity, json, ok, user};
    use crate::support::run_fail;

    #[test]
    fn add_and_remove_user() {
        let group = group();
        let user = user();
        let member = ["--user-id", user.id.as_str(), group.id.as_str()];
        let command =
            |action: &'static str| ["group", "user", action, member[0], member[1], member[2]];

        ok(&command("set"));
        ok(&command("show"));
        assert!(contains_id(
            &json(&["group", "user", "list", &group.id]),
            &user.id
        ));
        assert!(contains_id(
            &json(&["user", "groups", "--user-id", &user.id]),
            &group.id
        ));

        ok(&command("delete"));
        run_fail(identity(&command("show")));
        assert!(!contains_id(
            &json(&["group", "user", "list", &group.id]),
            &user.id
        ));
    }
}
