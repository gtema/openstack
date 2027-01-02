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
    use crate::block_storage::v3::fixtures::{json, ok, project, volume, volume_type};
    use crate::support::{Cleanup, run_fail, unique_name};

    #[test]
    #[ignore = "`type create` sends POST to `types/{id}/action`"]
    fn create() {
        let name = unique_name();
        let created = json(&["type", "create", "--name", &name]);
        let id = created["id"].as_str().expect("id of the created type");
        let _delete = Cleanup::new(volume(&["type", "delete", id]));
        assert_eq!(name.as_str(), created["name"]);
    }

    #[test]
    fn crud() {
        let volume_type = volume_type();
        let id = volume_type.id.as_str();

        let shown = json(&["type", "show", id]);
        assert_eq!(volume_type.name.as_str(), shown["name"]);
        assert_eq!(false, shown["is_public"], "{shown}");

        ok(&[
            "type",
            "set",
            id,
            "--description",
            "changed",
            "--is-public",
            "true",
        ]);
        let shown = json(&["type", "show", id]);
        assert_eq!("changed", shown["description"]);
        assert_eq!(true, shown["is_public"], "{shown}");
        let listed = json(&["type", "list"]);
        assert!(listed.to_string().contains(id), "{listed}");
    }

    #[test]
    fn extra_specs() {
        let volume_type = volume_type();
        let id = volume_type.id.as_str();

        ok(&["type", "extraspecs", "create", id, "--extra-specs", "a=1"]);
        let listed = json(&["type", "extraspecs", "list", id]);
        assert!(listed.to_string().contains("\"a\""), "{listed}");
        ok(&["type", "extraspecs", "set", "a", id, "--property", "a=2"]);
        let shown = json(&["type", "extraspecs", "show", "a", id]);
        assert!(shown.to_string().contains("\"2\""), "{shown}");
        ok(&["type", "extraspecs", "delete", "a", id]);
        run_fail(volume(&["type", "extraspecs", "show", "a", id]));
    }

    #[test]
    fn encryption() {
        let volume_type = volume_type();
        let id = volume_type.id.as_str();

        let created = json(&[
            "type",
            "encryption",
            "create",
            id,
            "--provider",
            "luks",
            "--control-location",
            "front-end",
            "--key-size",
            "256",
        ]);
        let encryption = created["encryption_id"]
            .as_str()
            .unwrap_or_else(|| panic!("no encryption_id in {created}"));
        ok(&[
            "type",
            "encryption",
            "set",
            encryption,
            id,
            "--key-size",
            "512",
        ]);
        ok(&["type", "encryption", "delete", encryption, id]);
        // Gone, so it can be created again.
        ok(&[
            "type",
            "encryption",
            "create",
            id,
            "--provider",
            "luks",
            "--control-location",
            "front-end",
        ]);
    }

    #[test]
    #[ignore = "`encryption list` expects a list, Cinder returns one object"]
    fn encryption_list() {
        let volume_type = volume_type();
        let id = volume_type.id.as_str();

        ok(&[
            "type",
            "encryption",
            "create",
            id,
            "--provider",
            "luks",
            "--control-location",
            "front-end",
        ]);
        let listed = json(&["type", "encryption", "list", id]);
        assert!(listed.to_string().contains("luks"), "{listed}");
    }

    #[test]
    fn project_access() {
        let (volume_type, project) = (volume_type(), project());
        let id = volume_type.id.as_str();

        ok(&["type", "add-project-access", id, "--project", &project.id]);
        // Adding the same access again is a conflict.
        run_fail(volume(&[
            "type",
            "add-project-access",
            id,
            "--project",
            &project.id,
        ]));
        ok(&[
            "type",
            "remove-project-access",
            id,
            "--project",
            &project.id,
        ]);
        run_fail(volume(&[
            "type",
            "remove-project-access",
            id,
            "--project",
            &project.id,
        ]));
    }
}
