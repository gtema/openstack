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

use crate::action::Action;
use crate::cloud_worker::types::{self as cloud_types, ApiRequest};
use crate::components::generic_resource_view::GenericResourceView;
use crate::components::resource_behaviour::{
    GeneratedResourceBehaviour, Mutation, ResourceBehaviour,
};
use crate::mode::Mode;
use serde_json::Value;

pub struct IdentityProjectsBehaviour;

impl ResourceBehaviour for IdentityProjectsBehaviour {
    type Filter = cloud_types::IdentityProjectList;

    fn view_key() -> &'static str {
        super::generated::project::Generated::view_key()
    }
    fn title() -> &'static str {
        super::generated::project::Generated::title()
    }
    fn mode() -> Mode {
        super::generated::project::Generated::mode()
    }
    fn request_from_filter(filter: &Self::Filter) -> ApiRequest {
        super::generated::project::Generated::request_from_filter(filter)
    }
    fn matches_request(request: &ApiRequest) -> bool {
        super::generated::project::Generated::matches_request(request)
    }
    fn confirm_request(
        action: &Action,
        selected: Option<&serde_json::Value>,
    ) -> Option<ApiRequest> {
        if let Action::IdentityProjectOp {
            key,
            op: crate::action::IdentityProjectOp::FlipEnable,
        } = action
            && *key == Self::view_key()
        {
            let sel = selected?;
            let enabled = crate::components::view_render::get(sel, "/enabled")?.as_bool()?;
            let id = crate::components::view_render::get_str(sel, "/id")?;
            let body = crate::cloud_worker::identity::v3::project::set::ProjectBuilder::default()
                .enabled(!enabled)
                .build()
                .ok()?;
            let mut builder =
                crate::cloud_worker::identity::v3::IdentityProjectSetBuilder::default();
            builder.id(id.to_string()).project(body);
            if let Some(name) = crate::components::view_render::get_str(sel, "/name") {
                builder.name(name.to_string());
            }
            Some(ApiRequest::from(
                cloud_types::IdentityProjectApiRequest::Set(Box::new(builder.build().ok()?)),
            ))
        } else {
            None
        }
    }
    fn handle_mutation_response(request: &ApiRequest, data: &Value) -> Option<Vec<Mutation>> {
        if let ApiRequest::Identity(cloud_types::IdentityApiRequest::Project(req)) = request
            && let cloud_types::IdentityProjectApiRequest::Set(_) = &**req
            && let Some(id) = data.get("id").and_then(|v| v.as_str().map(String::from))
        {
            return Some(vec![Mutation::UpdateRow(id, data.clone())]);
        }
        None
    }
    fn filter_carry_action(
        action: &Action,
        selected: Option<&serde_json::Value>,
        _filter: &Self::Filter,
    ) -> Vec<Action> {
        if let Action::SwitchToProject = action
            && let Some(sel) = selected
        {
            let scope = openstack_sdk::types::identity::v3::Project {
                id: crate::components::view_render::get_str(sel, "/id").map(|s| s.to_string()),
                name: crate::components::view_render::get_str(sel, "/name").map(|s| s.to_string()),
                domain: Some(openstack_sdk::types::identity::v3::Domain {
                    id: crate::components::view_render::get_str(sel, "/domain_id")
                        .map(|s| s.to_string()),
                    name: None,
                }),
            };
            return vec![Action::CloudChangeScope(Box::new(
                openstack_sdk::auth::authtoken::AuthTokenScope::Project(scope),
            ))];
        }
        Vec::new()
    }
}

pub type IdentityProjects = GenericResourceView<'static, IdentityProjectsBehaviour>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud_worker::types::ConfirmableRequest;
    use crate::components::resource_behaviour::Mutation;
    use crate::components::resource_behaviour::ResourceBehaviour;

    fn make_project(id: &str, name: &str, domain_id: &str) -> serde_json::Value {
        serde_json::json!({
            "id": id,
            "name": name,
            "domain_id": domain_id,
            "enabled": true,
            "description": "test project"
        })
    }

    #[test]
    fn view_key_and_title() {
        assert_eq!(IdentityProjectsBehaviour::view_key(), "identity.project");
        assert_eq!(IdentityProjectsBehaviour::title(), "Projects");
        assert_eq!(
            IdentityProjectsBehaviour::mode(),
            Mode::Resource(crate::mode::IDENTITY_PROJECT)
        );
    }

    #[test]
    fn request_from_filter_creates_list_request() {
        let filter = cloud_types::IdentityProjectList::default();
        let request = IdentityProjectsBehaviour::request_from_filter(&filter);
        assert!(matches!(
            request,
            ApiRequest::Identity(cloud_types::IdentityApiRequest::Project(boxreq))
            if matches!(*boxreq, cloud_types::IdentityProjectApiRequest::List(_))
        ));
    }

    #[test]
    fn matches_request_returns_true_for_list() {
        let filter = cloud_types::IdentityProjectList::default();
        let request = IdentityProjectsBehaviour::request_from_filter(&filter);
        assert!(IdentityProjectsBehaviour::matches_request(&request));
    }

    #[test]
    fn matches_request_returns_false_for_unrelated() {
        let del = crate::cloud_worker::identity::v3::IdentityProjectDeleteBuilder::default()
            .id("test".into())
            .build()
            .unwrap();
        let req = ApiRequest::from(cloud_types::IdentityProjectApiRequest::Delete(Box::new(
            del,
        )));
        assert!(!IdentityProjectsBehaviour::matches_request(&req));
    }

    #[test]
    fn filter_carry_action_switch_project_with_selected() {
        let project = make_project("proj-1", "test-proj", "domain-1");
        let actions = IdentityProjectsBehaviour::filter_carry_action(
            &Action::SwitchToProject,
            Some(&project),
            &cloud_types::IdentityProjectList::default(),
        );
        assert_eq!(actions.len(), 1);
        assert!(matches!(actions[0], Action::CloudChangeScope(_)));
    }

    #[test]
    fn filter_carry_action_without_selected() {
        let actions = IdentityProjectsBehaviour::filter_carry_action(
            &Action::SwitchToProject,
            None,
            &cloud_types::IdentityProjectList::default(),
        );
        assert!(actions.is_empty());
    }

    #[test]
    fn filter_carry_action_returns_empty_for_unrelated() {
        let project = make_project("proj-1", "test-proj", "domain-1");
        let actions = IdentityProjectsBehaviour::filter_carry_action(
            &Action::Tick,
            Some(&project),
            &cloud_types::IdentityProjectList::default(),
        );
        assert!(actions.is_empty());
    }

    fn flip(key: crate::mode::ViewKey) -> Action {
        Action::IdentityProjectOp {
            key,
            op: crate::action::IdentityProjectOp::FlipEnable,
        }
    }

    fn confirm_message(enabled: bool) -> Option<String> {
        let row = serde_json::json!({ "id": "id-1", "name": "foo", "enabled": enabled });
        IdentityProjectsBehaviour::confirm_request(&flip(crate::mode::IDENTITY_PROJECT), Some(&row))
            .and_then(|req| req.get_confirm_message())
    }

    #[test]
    fn confirm_request_disables_enabled_project() {
        assert_eq!(
            confirm_message(true).as_deref(),
            Some("Disable Identity Project foo ?")
        );
    }

    #[test]
    fn confirm_request_enables_disabled_project() {
        assert_eq!(
            confirm_message(false).as_deref(),
            Some("Enable Identity Project foo ?")
        );
    }

    #[test]
    fn flip_enable_is_never_sent_without_confirmation() {
        let row = serde_json::json!({ "id": "id-1", "enabled": true });
        assert!(
            IdentityProjectsBehaviour::action_to_request(
                &flip(crate::mode::IDENTITY_PROJECT),
                Some(&row)
            )
            .is_none()
        );
    }

    #[test]
    fn confirm_request_needs_selection_state_and_own_key() {
        let action = flip(crate::mode::IDENTITY_PROJECT);
        assert!(IdentityProjectsBehaviour::confirm_request(&action, None).is_none());
        let no_state = serde_json::json!({ "id": "id-1" });
        assert!(IdentityProjectsBehaviour::confirm_request(&action, Some(&no_state)).is_none());
        let row = serde_json::json!({ "id": "id-1", "enabled": true });
        assert!(
            IdentityProjectsBehaviour::confirm_request(
                &flip(crate::mode::IDENTITY_USER),
                Some(&row)
            )
            .is_none()
        );
    }

    #[test]
    fn handle_mutation_response_updates_row_on_set() {
        let row = serde_json::json!({ "id": "id-1", "enabled": true });
        let request = IdentityProjectsBehaviour::confirm_request(
            &flip(crate::mode::IDENTITY_PROJECT),
            Some(&row),
        )
        .unwrap();
        let data = serde_json::json!({ "id": "id-1", "enabled": false });
        let mutations =
            IdentityProjectsBehaviour::handle_mutation_response(&request, &data).unwrap();
        assert!(matches!(
            mutations.as_slice(),
            [Mutation::UpdateRow(id, value)] if id == "id-1" && value == &data
        ));
    }
}
