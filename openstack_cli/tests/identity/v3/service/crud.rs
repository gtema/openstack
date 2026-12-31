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
    use crate::identity::v3::fixtures::{identity, json, ok};
    use crate::support::{Cleanup, run_fail, unique_name};

    #[test]
    fn crud() {
        let (name, service_type) = (unique_name(), unique_name());
        let created = json(&[
            "service",
            "create",
            "--name",
            &name,
            "--type",
            &service_type,
        ]);
        let id = created["id"].as_str().expect("id");
        let _delete = Cleanup::new(identity(&["service", "delete", id]));

        let shown = json(&["service", "show", id]);
        assert_eq!(name.as_str(), shown["name"]);
        assert_eq!(service_type.as_str(), shown["type"]);
        assert_eq!(true, shown["enabled"]);

        let new_name = unique_name();
        ok(&[
            "service",
            "set",
            id,
            "--name",
            &new_name,
            "--enabled",
            "false",
        ]);
        let shown = json(&["service", "show", id]);
        assert_eq!(new_name.as_str(), shown["name"]);
        assert_eq!(false, shown["enabled"]);
        assert_eq!(service_type.as_str(), shown["type"]);

        ok(&["service", "delete", id]);
        run_fail(identity(&["service", "show", id]));
    }
}
