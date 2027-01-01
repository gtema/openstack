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
    use crate::placement::v1::fixtures::{create_class, custom_name, json, ok, placement};
    use crate::support::{Cleanup, run_fail};

    #[test]
    fn crud() {
        let name = custom_name();
        create_class(&["resource-class", "create12", "--name", &name], &name);
        let _delete = Cleanup::new(placement(&["resource-class", "delete12", &name]));

        assert_eq!(
            name.as_str(),
            json(&["resource-class", "show12", &name])["name"]
        );
        let listed = json(&["resource-class", "list12"]);
        assert!(listed.to_string().contains(&name), "{listed}");

        // Rename, microversion 1.2 to 1.6
        let new_name = custom_name();
        let _delete_new = Cleanup::new(placement(&["resource-class", "delete12", &new_name]));
        ok(&["resource-class", "set12", &name, "--name", &new_name]);
        ok(&["resource-class", "show12", &new_name]);
        run_fail(placement(&["resource-class", "show12", &name]));

        ok(&["resource-class", "delete12", &new_name]);
        run_fail(placement(&["resource-class", "show12", &new_name]));
    }

    /// Since microversion 1.7 `set` creates the class.
    #[test]
    fn set_creates() {
        let name = custom_name();
        let _delete = Cleanup::new(placement(&["resource-class", "delete12", &name]));
        create_class(&["resource-class", "set17", &name], &name);
    }
}
