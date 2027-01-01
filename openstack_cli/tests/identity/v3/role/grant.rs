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
    use crate::identity::v3::fixtures::{
        contains_id, domain, group, identity, json, ok, project, role, user,
    };
    use crate::support::run_fail;

    /// Grant the role to the actor on the target, check and revoke it.
    #[track_caller]
    fn grant(target: &str, actor: &str, target_id: &str, actor_id: &str, role_id: &str) {
        let target_arg = format!("--{target}-id");
        let mut args = vec![target, actor, "role", "set", &target_arg, target_id];
        // The user is an option, the group is positional.
        if actor == "user" {
            args.push("--user-id");
        }
        args.push(actor_id);
        let role_command = |action: &'static str| {
            let mut command = args.clone();
            command[3] = action;
            if action != "list" {
                command.push(role_id);
            }
            command
        };

        ok(&role_command("set"));
        ok(&role_command("show"));
        assert!(contains_id(&json(&role_command("list")), role_id));

        ok(&role_command("delete"));
        run_fail(identity(&role_command("show")));
        assert!(!contains_id(&json(&role_command("list")), role_id));
    }

    #[test]
    fn user_on_project() {
        let (project, user, role) = (project(), user(), role());
        grant("project", "user", &project.id, &user.id, &role.id);
    }

    #[test]
    fn group_on_project() {
        let (project, group, role) = (project(), group(), role());
        grant("project", "group", &project.id, &group.id, &role.id);
    }

    #[test]
    fn user_on_domain() {
        let (domain, user, role) = (domain(), user(), role());
        grant("domain", "user", &domain.id, &user.id, &role.id);
    }

    #[test]
    fn group_on_domain() {
        let (domain, group, role) = (domain(), group(), role());
        grant("domain", "group", &domain.id, &group.id, &role.id);
    }

    #[test]
    fn assignment_is_listed() {
        let (project, user, role) = (project(), user(), role());
        ok(&[
            "project",
            "user",
            "role",
            "set",
            "--project-id",
            &project.id,
            "--user-id",
            &user.id,
            &role.id,
        ]);

        let assignments = json(&[
            "role-assignment",
            "list",
            "--user-id",
            &user.id,
            "--scope-project-id",
            &project.id,
        ]);
        assert_eq!(
            role.id.as_str(),
            assignments[0]["role"]["id"],
            "{assignments}"
        );
        assert!(contains_id(
            &json(&["user", "projects", "--user-id", &user.id]),
            &project.id
        ));
    }
}
