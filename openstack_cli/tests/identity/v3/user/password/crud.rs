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

//! Password of an own user: reset by an administrator, changed by the user.

mod admin {
    use crate::identity::v3::fixtures::{Resource, domain, identity, json, ok, project};
    use crate::support::{Cleanup, osc, run, run_fail, unique_name};
    use std::process::Command;
    use tempfile::TempDir;

    /// Credentials of a throwaway user.
    struct Login {
        name: String,
        domain_id: String,
        /// `OS_PROJECT_ID` or `OS_DOMAIN_ID` of the token.
        scope: (&'static str, String),
    }

    /// URL of the identity service.
    #[track_caller]
    fn auth_url() -> String {
        let catalog = crate::support::run_json({
            let mut command = crate::support::osc_admin();
            command.args(["catalog", "list"]);
            command
        });
        let identity = catalog
            .as_array()
            .and_then(|list| list.iter().find(|entry| entry["type"] == "identity"));
        let url = identity
            .and_then(|entry| entry["endpoints"].as_array())
            .and_then(|list| list.iter().find(|item| item["interface"] == "public"))
            .and_then(|item| item["url"].as_str())
            .unwrap_or_default();
        assert!(!url.is_empty(), "no identity endpoint in {catalog}");
        url.to_string()
    }

    impl Login {
        /// Command of the CLI authenticating as the user. It has its own empty
        /// home, so that no cached token hides a wrong password.
        #[track_caller]
        fn osc(&self, password: &str) -> (Command, TempDir) {
            let home = tempfile::tempdir().unwrap_or_else(|e| panic!("no temp dir: {e}"));
            let mut command = osc();
            for (key, _) in std::env::vars_os() {
                if key.to_string_lossy().starts_with("OS_") {
                    command.env_remove(key);
                }
            }
            command
                .env("HOME", home.path())
                .env("OS_AUTH_URL", auth_url())
                .env("OS_AUTH_TYPE", "password")
                .env("OS_USERNAME", &self.name)
                .env("OS_PASSWORD", password)
                .env("OS_USER_DOMAIN_ID", &self.domain_id)
                .env(self.scope.0, &self.scope.1)
                .args(["--cloud-config-from-env"]);
            (command, home)
        }

        #[track_caller]
        fn can_log_in(&self, password: &str) {
            let (mut command, _home) = self.osc(password);
            command.args(["auth", "login"]);
            run(command);
        }

        #[track_caller]
        fn cannot_log_in(&self, password: &str) {
            let (mut command, _home) = self.osc(password);
            command.args(["auth", "login"]);
            let error = run_fail(command);
            assert!(
                error.contains("requires authentication"),
                "unexpected error: {error}"
            );
        }
    }

    /// ID of a role which exists in every cloud.
    #[track_caller]
    fn role_id(name: &str) -> String {
        let roles = json(&["role", "list", "--name", name]);
        let id = roles[0]["id"].as_str().unwrap_or_default();
        assert!(!id.is_empty(), "no role {name}");
        id.to_string()
    }

    /// User with a password in the domain, deleted on drop.
    #[track_caller]
    fn user_with_password(domain_id: &str, password: &str) -> (String, String, Cleanup) {
        let name = unique_name();
        let created = json(&[
            "user",
            "create",
            "--name",
            &name,
            "--domain-id",
            domain_id,
            "--password",
            password,
        ]);
        let id = created["id"].as_str().unwrap_or_default().to_string();
        assert!(!id.is_empty(), "no id in {created}");
        let delete = Cleanup::new(identity(&["user", "delete", &id]));
        (id, name, delete)
    }

    /// User which may log in to the project.
    #[track_caller]
    fn member(project: &Resource, password: &str) -> (String, Login, Cleanup) {
        let (id, name, delete) = user_with_password("default", password);
        ok(&[
            "project",
            "user",
            "role",
            "set",
            "--project-id",
            &project.id,
            "--user-id",
            &id,
            &role_id("member"),
        ]);
        let login = Login {
            name,
            domain_id: "default".into(),
            scope: ("OS_PROJECT_ID", project.id.clone()),
        };
        (id, login, delete)
    }

    #[test]
    fn reset_by_admin() {
        let project = project();
        let (old, new) = (unique_name(), unique_name());
        let (id, user, _user) = member(&project, &old);
        user.can_log_in(&old);

        ok(&["user", "set", &id, "--password", &new]);

        user.can_log_in(&new);
        user.cannot_log_in(&old);
    }

    #[test]
    fn reset_by_domain_manager() {
        let domain = domain();
        let (manager_password, old, new) = (unique_name(), unique_name(), unique_name());
        let (manager_id, manager_name, _manager) =
            user_with_password(&domain.id, &manager_password);
        ok(&[
            "domain",
            "user",
            "role",
            "set",
            "--domain-id",
            &domain.id,
            "--user-id",
            &manager_id,
            &role_id("manager"),
        ]);
        let manager = Login {
            name: manager_name,
            domain_id: domain.id.clone(),
            scope: ("OS_DOMAIN_ID", domain.id.clone()),
        };
        let (id, name, _user) = user_with_password(&domain.id, &old);
        // Without a role the user can only get an unscoped token.
        let project_name = unique_name();
        let created = json(&[
            "project",
            "create",
            "--name",
            &project_name,
            "--domain-id",
            &domain.id,
        ]);
        let project_id = created["id"].as_str().unwrap_or_default();
        let _project = Cleanup::new(identity(&["project", "delete", project_id]));
        ok(&[
            "project",
            "user",
            "role",
            "set",
            "--project-id",
            project_id,
            "--user-id",
            &id,
            &role_id("member"),
        ]);
        let user = Login {
            name,
            domain_id: domain.id.clone(),
            scope: ("OS_PROJECT_ID", project_id.to_string()),
        };
        user.can_log_in(&old);

        let (mut command, _home) = manager.osc(&manager_password);
        command.args(["identity", "user", "set", &id, "--password", &new]);
        run(command);

        user.can_log_in(&new);
        user.cannot_log_in(&old);
    }

    #[test]
    fn changed_by_user() {
        let project = project();
        let (old, new) = (unique_name(), unique_name());
        let (_, user, _user) = member(&project, &old);
        let change = |current: &str, original: &str| {
            let (mut command, home) = user.osc(current);
            command.args([
                "identity",
                "user",
                "password",
                "set",
                "--current-user",
                "--original-password",
                original,
                "--password",
                &new,
            ]);
            (command, home)
        };

        // The original password has to be right.
        let (command, _home) = change(&old, "wrong");
        run_fail(command);
        user.can_log_in(&old);

        let (command, _home) = change(&old, &old);
        run(command);

        user.can_log_in(&new);
        user.cannot_log_in(&old);
    }
}
