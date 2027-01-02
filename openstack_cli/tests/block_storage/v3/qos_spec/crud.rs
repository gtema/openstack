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
    use crate::block_storage::v3::fixtures::{json, ok, qos_spec, volume};
    use crate::support::run_fail;

    #[test]
    fn crud() {
        let spec = qos_spec();
        let id = spec.id.as_str();

        let shown = json(&["qos-spec", "show", id]);
        assert!(shown.to_string().contains(&spec.name), "{shown}");
        let listed = json(&["qos-spec", "list"]);
        assert!(listed.to_string().contains(id), "{listed}");
        json(&["qos-spec", "association", "list", id]);
        ok(&["qos-spec", "disassociate-all", id]);

        ok(&["qos-spec", "delete", id]);
        run_fail(volume(&["qos-spec", "show", id]));
    }

    #[test]
    #[ignore = "`qos-spec` responses are not unwrapped from `qos_specs`"]
    fn keys() {
        let spec = qos_spec();
        let id = spec.id.as_str();

        ok(&["qos-spec", "set", id, "--qos-specs", "total_iops_sec=100"]);
        let shown = json(&["qos-spec", "show", id]);
        assert_eq!(spec.name.as_str(), shown["name"]);
        assert_eq!("100", shown["specs"]["total_iops_sec"], "{shown}");

        ok(&["qos-spec", "delete-keys", id, "--keys", "total_iops_sec"]);
        let shown = json(&["qos-spec", "show", id]);
        assert!(shown["specs"]["total_iops_sec"].is_null(), "{shown}");
    }
}
