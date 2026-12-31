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
    use crate::compute::v2::fixtures::json;

    #[test]
    fn list() {
        let services = json(&["service", "list20", "--binary", "nova-compute"]);
        let host = services[0]["host"].as_str().expect("compute host");

        let services = json(&["service", "list20", "--host", host]);
        let services = services.as_array().expect("list");
        assert!(!services.is_empty());
        assert!(services.iter().all(|x| x["host"] == host), "{services:?}");
    }
}
