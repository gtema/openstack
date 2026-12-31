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
    use crate::placement::v1::fixtures::{custom_name, json, ok, placement};
    use crate::support::{Cleanup, run_fail};

    #[test]
    fn crud() {
        let name = custom_name();
        ok(&["trait", "set16", &name]);
        let _delete = Cleanup::new(placement(&["trait", "delete16", &name]));

        ok(&["trait", "show16", &name]);
        let listed = json(&["trait", "list16", "--name", &format!("in:{name}")]);
        assert!(listed.to_string().contains(&name), "{listed}");

        ok(&["trait", "delete16", &name]);
        run_fail(placement(&["trait", "show16", &name]));
    }
}
