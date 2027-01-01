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
    use crate::compute::v2::fixtures::{json, ok, project};

    #[test]
    fn crud() {
        // Quota of a project which only this test uses
        let project = project();
        let id = project.id.as_str();
        let defaults = json(&["quota-set", "defaults20", id]);

        ok(&[
            "quota-set",
            "set257",
            id,
            "--instances",
            "3",
            "--cores",
            "7",
        ]);
        let shown = json(&["quota-set", "show20", id]);
        assert_eq!(3, shown["instances"]);
        assert_eq!(7, shown["cores"]);
        let details = json(&["quota-set", "details20", id]);
        assert_eq!(3, details["instances"]["limit"], "{details}");

        ok(&["quota-set", "delete20", id]);
        let shown = json(&["quota-set", "show20", id]);
        assert_eq!(defaults["instances"], shown["instances"]);
        assert_eq!(defaults["cores"], shown["cores"]);
    }
}
