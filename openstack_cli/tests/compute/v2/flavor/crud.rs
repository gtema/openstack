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
    use crate::compute::v2::fixtures::{admin, find, flavor, json, ok, project};
    use crate::support::{Cleanup, run_fail, unique_name};

    #[test]
    fn crud() {
        let flavor = flavor();
        let id = flavor.id.as_str();

        let shown = json(&["flavor", "show20", id]);
        assert_eq!(flavor.name.as_str(), shown["name"]);
        assert_eq!(64, shown["ram"]);
        assert_eq!(1, shown["vcpus"]);
        assert_eq!(false, shown["os-flavor-access:is_public"]);

        // `show20` has no description, check what `set255` returns
        let updated = json(&["flavor", "set255", id, "--description", "changed"]);
        assert_eq!("changed", updated["description"]);

        let list = json(&["flavor", "list20", "--is-public", "false"]);
        assert!(find(&list, "id", id).is_some(), "{list}");

        ok(&["flavor", "delete", id]);
        run_fail(admin(&["compute", "flavor", "show20", id]));
    }

    #[test]
    fn extra_specs() {
        let flavor = flavor();
        let id = flavor.id.as_str();
        let key = unique_name();
        let spec = format!("{key}=first");

        // The spec is added, but `create` fails on the response (see
        // `extra_specs_write`)
        let mut create = admin(&["compute", "flavor", "extraspecs", "create", id]);
        create.args(["--extra-specs", &spec]);
        create.output().expect("osc runs");

        let list = json(&["flavor", "extraspecs", "list21", id]);
        assert_eq!("first", list[&key], "{list}");
        let shown = json(&["flavor", "extraspecs", "show21", id, &key]);
        assert_eq!("first", shown[&key], "{shown}");

        ok(&["flavor", "extraspecs", "delete", id, &key]);
        run_fail(admin(&[
            "compute",
            "flavor",
            "extraspecs",
            "show21",
            id,
            &key,
        ]));
    }

    #[test]
    fn extra_specs_write() {
        let flavor = flavor();
        let id = flavor.id.as_str();
        let key = unique_name();

        let spec = format!("{key}=first");
        ok(&["flavor", "extraspecs", "create", id, "--extra-specs", &spec]);

        let spec = format!("{key}=second");
        ok(&["flavor", "extraspecs", "set", id, &key, "--property", &spec]);
        let shown = json(&["flavor", "extraspecs", "show21", id, &key]);
        assert_eq!("second", shown[&key], "{shown}");
    }

    #[test]
    fn access() {
        let project = project();
        let flavor = flavor();
        let id = flavor.id.as_str();

        ok(&["flavor", "access", "add", id, "--tenant", &project.id]);
        let _remove = Cleanup::new(admin(&[
            "compute",
            "flavor",
            "access",
            "remove",
            id,
            "--tenant",
            &project.id,
        ]));
        let list = json(&["flavor", "access", "list21", id]);
        assert!(find(&list, "tenant_id", &project.id).is_some(), "{list}");

        ok(&["flavor", "access", "remove", id, "--tenant", &project.id]);
        let list = json(&["flavor", "access", "list21", id]);
        assert!(find(&list, "tenant_id", &project.id).is_none(), "{list}");
    }
}
