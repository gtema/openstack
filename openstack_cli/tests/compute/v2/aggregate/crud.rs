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
    use crate::compute::v2::fixtures::{admin, aggregate, find, json, ok};
    use crate::support::{Cleanup, run_fail, unique_name};

    #[test]
    fn crud() {
        let aggregate = aggregate();
        let id = aggregate.id.as_str();

        let shown = json(&["aggregate", "show21", id]);
        assert_eq!(aggregate.name.as_str(), shown["name"]);

        let list = json(&["aggregate", "list21"]);
        assert!(find(&list, "name", &aggregate.name).is_some(), "{list}");

        ok(&["aggregate", "delete", id]);
        run_fail(admin(&["compute", "aggregate", "show21", id]));
    }

    #[test]
    fn set_name() {
        let aggregate = aggregate();
        let id = aggregate.id.as_str();

        let new_name = unique_name();
        ok(&["aggregate", "set21", id, "--name", &new_name]);
        assert_eq!(
            new_name.as_str(),
            json(&["aggregate", "show21", id])["name"]
        );
    }

    #[test]
    fn metadata() {
        let aggregate = aggregate();
        let id = aggregate.id.as_str();
        let key = unique_name();

        let item = format!("{key}=value");
        ok(&["aggregate", "set-metadata", id, "--metadata", &item]);
        let shown = json(&["aggregate", "show21", id]);
        assert_eq!("value", shown["metadata"][&key], "{shown}");
    }

    #[test]
    fn host() {
        let services = json(&["service", "list20", "--binary", "nova-compute"]);
        let host = services[0]["host"].as_str().expect("compute host");
        let aggregate = aggregate();
        let id = aggregate.id.as_str();

        ok(&["aggregate", "add-host", id, "--host", host]);
        // Aggregate with hosts can not be deleted
        let _remove = Cleanup::new(admin(&[
            "compute",
            "aggregate",
            "remove-host",
            id,
            "--host",
            host,
        ]));
        let hosts = json(&["aggregate", "show21", id])["hosts"].clone();
        assert_eq!(serde_json::json!([host]), hosts);

        ok(&["aggregate", "remove-host", id, "--host", host]);
        let hosts = json(&["aggregate", "show21", id])["hosts"].clone();
        assert_eq!(serde_json::json!([]), hosts);
    }
}
