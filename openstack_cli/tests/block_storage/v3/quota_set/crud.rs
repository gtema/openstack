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
    use crate::block_storage::v3::fixtures::{json, ok, project};

    #[test]
    fn crud() {
        // Quota of a project which only this test uses
        let project = project();
        let id = project.id.as_str();
        let defaults = json(&["quota-set", "defaults", "--project-id", id]);

        ok(&[
            "quota-set",
            "set",
            "--project-id",
            id,
            "--quota-set",
            "volumes=3",
            "--quota-set",
            "snapshots=4",
        ]);
        let shown = json(&["quota-set", "show", "--project-id", id]);
        assert_eq!(3, shown["volumes"], "{shown}");
        assert_eq!(4, shown["snapshots"], "{shown}");

        ok(&["quota-set", "delete", "--project-id", id]);
        let shown = json(&["quota-set", "show", "--project-id", id]);
        assert_eq!(defaults["volumes"], shown["volumes"]);
        assert_eq!(defaults["snapshots"], shown["snapshots"]);
    }
}
