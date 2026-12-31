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
        let id = unique_name();
        json(&["region", "create", "--id", &id, "--description", "first"]);
        let _delete = Cleanup::new(identity(&["region", "delete", &id]));

        assert_eq!("first", json(&["region", "show", &id])["description"]);
        assert!(contains_id(&json(&["region", "list"]), &id));

        ok(&["region", "set", &id, "--description", "second"]);
        assert_eq!("second", json(&["region", "show", &id])["description"]);

        ok(&["region", "delete", &id]);
        run_fail(identity(&["region", "show", &id]));
    }
}
