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
    use crate::identity::v3::fixtures::{contains_id, identity, json, ok, service};
    use crate::support::{Cleanup, run_fail};

    #[test]
    fn crud() {
        let service = service();
        let created = json(&[
            "endpoint",
            "create",
            "--service-id",
            &service.id,
            "--interface",
            "public",
            "--url",
            "http://example.com/one",
        ]);
        let id = created["id"].as_str().expect("id");
        let _delete = Cleanup::new(identity(&["endpoint", "delete", id]));

        let shown = json(&["endpoint", "show", id]);
        assert_eq!("public", shown["interface"]);
        assert_eq!("http://example.com/one", shown["url"]);
        assert!(contains_id(
            &json(&["endpoint", "list", "--service-id", &service.id]),
            id
        ));

        ok(&[
            "endpoint",
            "set",
            id,
            "--interface",
            "internal",
            "--url",
            "http://example.com/two",
        ]);
        let shown = json(&["endpoint", "show", id]);
        assert_eq!("internal", shown["interface"]);
        assert_eq!("http://example.com/two", shown["url"]);

        ok(&["endpoint", "delete", id]);
        run_fail(identity(&["endpoint", "show", id]));
    }
}
