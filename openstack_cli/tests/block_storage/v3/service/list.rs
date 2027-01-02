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
    use crate::block_storage::v3::fixtures::json;

    #[test]
    fn services_and_pools() {
        let services = json(&["service", "list"]);
        assert!(
            services.to_string().contains("cinder-scheduler"),
            "{services}"
        );
        let pools = json(&["scheduler-stat", "pool", "list"]);
        assert!(
            pools.as_array().is_some_and(|pools| !pools.is_empty()),
            "{pools}"
        );
        // Without clustering the list is empty.
        json(&["cluster", "list"]);
    }
}
