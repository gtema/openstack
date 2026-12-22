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

impl TryFrom<&serde_json::Value> for cloud_types::IdentityUserDelete {
    type Error = crate::cloud_worker::identity::v3::IdentityUserDeleteBuilderError;
    fn try_from(value: &serde_json::Value) -> Result<Self, Self::Error> {
        let mut builder = crate::cloud_worker::identity::v3::IdentityUserDeleteBuilder::default();
        if let Some(val) = crate::components::view_render::get_str(value, "/id") {
            builder.id(val.to_string());
        }
        if let Some(val) = crate::components::view_render::get_str(value, "/name") {
            builder.name(val.to_string());
        }
        builder.build()
    }
}

impl TryFrom<&serde_json::Value> for cloud_types::IdentityUserApplicationCredentialList {
    type Error =
        crate::cloud_worker::identity::v3::IdentityUserApplicationCredentialListBuilderError;
    fn try_from(value: &serde_json::Value) -> Result<Self, Self::Error> {
        let mut builder =
            crate::cloud_worker::identity::v3::IdentityUserApplicationCredentialListBuilder::default(
            );
        if let Some(val) = crate::components::view_render::get_str(value, "/id") {
            builder.user_id(val.to_string());
        }
        if let Some(val) = crate::components::view_render::get_str(value, "/name") {
            builder.user_name(val.to_string());
        }
        builder.build()
    }
}

pub struct IdentityUsersBehaviour;

impl ResourceBehaviour for IdentityUsersBehaviour {
    type Filter = cloud_types::IdentityUserList;

    fn view_key() -> &'static str {
        super::generated::user::Generated::view_key()
    }
    fn title() -> &'static str {
        super::generated::user::Generated::title()
    }
    fn mode() -> Mode {
        super::generated::user::Generated::mode()
    }
    fn request_from_filter(filter: &Self::Filter) -> ApiRequest {
        super::generated::user::Generated::request_from_filter(filter)
    }
    fn matches_request(request: &ApiRequest) -> bool {
        super::generated::user::Generated::matches_request(request)
    }
    fn confirm_request(
        action: &Action,
        selected: Option<&serde_json::Value>,
    ) -> Option<ApiRequest> {
        let Action::IdentityUserOp { key, op } = action else {
            return None;
        };
        if *key != Self::view_key() {
            return None;
        }
        let sel = selected?;
        let request = match op {
            crate::action::IdentityUserOp::Delete => {
                let del = cloud_types::IdentityUserDelete::try_from(sel).ok()?;
                cloud_types::IdentityUserApiRequest::Delete(Box::new(del))
            }
            crate::action::IdentityUserOp::FlipEnable => {
                let enabled = crate::components::view_render::get(sel, "/enabled")?.as_bool()?;
                let id = crate::components::view_render::get_str(sel, "/id")?;
                let user = crate::cloud_worker::identity::v3::user::set::UserBuilder::default()
                    .enabled(!enabled)
                    .build()
                    .ok()?;
                let mut builder =
                    crate::cloud_worker::identity::v3::IdentityUserSetBuilder::default();
                builder.id(id.to_string()).user(user);
                if let Some(name) = crate::components::view_render::get_str(sel, "/name") {
                    builder.name(name.to_string());
                }
                cloud_types::IdentityUserApiRequest::Set(Box::new(builder.build().ok()?))
            }
        };
        Some(ApiRequest::from(request))
    }
    fn filter_carry_action(
        action: &Action,
        selected: Option<&serde_json::Value>,
        _filter: &Self::Filter,
    ) -> Vec<Action> {
        if let Action::ShowResource(key) = action
            && *key == crate::mode::IDENTITY_APPLICATION_CREDENTIAL
            && let Some(sel) = selected
            && let Ok(list) = cloud_types::IdentityUserApplicationCredentialList::try_from(sel)
        {
            return vec![
                Action::Mode {
                    mode: Mode::Resource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
                    stack: true,
                },
                Action::SetIdentityApplicationCredentialListFilters(list),
            ];
        }
        Vec::new()
    }
    fn handle_mutation_response(request: &ApiRequest, data: &Value) -> Option<Vec<Mutation>> {
        if let ApiRequest::Identity(cloud_types::IdentityApiRequest::User(req)) = request {
            if let cloud_types::IdentityUserApiRequest::Delete(del) = &**req {
                return Some(vec![Mutation::DeleteRow(del.id.clone())]);
            }
            if let cloud_types::IdentityUserApiRequest::Set(_) = &**req
                && let Some(id) = data.get("id").and_then(|v| v.as_str().map(String::from))
            {
                return Some(vec![Mutation::UpdateRow(id, data.clone())]);
            }
        }
        None
    }
}

pub type IdentityUsers = GenericResourceView<'static, IdentityUsersBehaviour>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::resource_behaviour::ResourceBehaviour;

    fn make_user(id: &str, name: &str, enabled: bool) -> serde_json::Value {
        serde_json::json!({
            "id": id,
            "name": name,
            "enabled": enabled,
            "domain_id": "default"
        })
    }

    #[test]
    fn view_key_and_title() {
        assert_eq!(IdentityUsersBehaviour::view_key(), "identity.user");
        assert_eq!(IdentityUsersBehaviour::title(), "Users");
        assert_eq!(
            IdentityUsersBehaviour::mode(),
            Mode::Resource(crate::mode::IDENTITY_USER)
        );
    }

    #[test]
    fn normalise_filter_passthrough() {
        let filter = cloud_types::IdentityUserList::default();
        let filter_clone = filter.clone();
        let norm = IdentityUsersBehaviour::normalise_filter(filter);
        assert_eq!(norm, filter_clone);
    }

    #[test]
    fn request_from_filter_creates_list_request() {
        let filter = cloud_types::IdentityUserList::default();
        let request = IdentityUsersBehaviour::request_from_filter(&filter);
        assert!(matches!(
            request,
            ApiRequest::Identity(cloud_types::IdentityApiRequest::User(boxreq))
            if matches!(*boxreq, cloud_types::IdentityUserApiRequest::List(_))
        ));
    }

    #[test]
    fn matches_request_returns_true_for_list() {
        let filter = cloud_types::IdentityUserList::default();
        let request = IdentityUsersBehaviour::request_from_filter(&filter);
        assert!(IdentityUsersBehaviour::matches_request(&request));
    }

    #[test]
    fn matches_request_returns_false_for_delete() {
        let del = crate::cloud_worker::identity::v3::IdentityUserDeleteBuilder::default()
            .id("test".into())
            .build()
            .unwrap();
        let request = ApiRequest::from(cloud_types::IdentityUserApiRequest::Delete(Box::new(del)));
        assert!(!IdentityUsersBehaviour::matches_request(&request));
    }

    #[test]
    fn handle_set_filter_action_returns_none() {
        let result = IdentityUsersBehaviour::handle_set_filter_action(&Action::Tick);
        assert!(result.is_none());
    }

    fn flip(key: crate::mode::ViewKey) -> Action {
        Action::IdentityUserOp {
            key,
            op: crate::action::IdentityUserOp::FlipEnable,
        }
    }

    #[test]
    fn confirm_request_flip_enable_inverts_state() {
        for enabled in [true, false] {
            let user = make_user("user-1", "test-user", enabled);
            let request = IdentityUsersBehaviour::confirm_request(
                &flip(crate::mode::IDENTITY_USER),
                Some(&user),
            );
            let body = crate::cloud_worker::identity::v3::user::set::UserBuilder::default()
                .enabled(!enabled)
                .build()
                .unwrap();
            let expected = crate::cloud_worker::identity::v3::IdentityUserSetBuilder::default()
                .id("user-1".into())
                .name("test-user".into())
                .user(body)
                .build()
                .unwrap();
            assert_eq!(
                request,
                Some(ApiRequest::from(cloud_types::IdentityUserApiRequest::Set(
                    Box::new(expected)
                )))
            );
        }
    }

    #[test]
    fn flip_enable_is_never_sent_without_confirmation() {
        let user = make_user("user-1", "test-user", true);
        assert!(
            IdentityUsersBehaviour::action_to_request(
                &flip(crate::mode::IDENTITY_USER),
                Some(&user)
            )
            .is_none()
        );
    }

    #[test]
    fn confirm_request_flip_enable_without_selected() {
        assert!(
            IdentityUsersBehaviour::confirm_request(&flip(crate::mode::IDENTITY_USER), None)
                .is_none()
        );
    }

    #[test]
    fn confirm_request_ignores_flip_enable_for_other_resource() {
        let user = make_user("user-1", "test-user", true);
        assert!(
            IdentityUsersBehaviour::confirm_request(
                &flip(crate::mode::IDENTITY_GROUP),
                Some(&user)
            )
            .is_none()
        );
    }

    #[test]
    fn action_to_request_returns_none_for_unrelated_action() {
        let user = make_user("user-1", "test-user", true);
        let result = IdentityUsersBehaviour::action_to_request(&Action::Tick, Some(&user));
        assert!(result.is_none());
    }

    #[test]
    fn confirm_request_delete_with_selected() {
        let user = make_user("user-1", "test-user", true);
        let result = IdentityUsersBehaviour::confirm_request(
            &Action::IdentityUserOp {
                key: crate::mode::IDENTITY_USER,
                op: crate::action::IdentityUserOp::Delete,
            },
            Some(&user),
        );
        assert!(result.is_some());
        let request = result.unwrap();
        assert!(matches!(
            request,
            ApiRequest::Identity(cloud_types::IdentityApiRequest::User(boxreq))
            if matches!(*boxreq, cloud_types::IdentityUserApiRequest::Delete(_))
        ));
    }

    #[test]
    fn confirm_request_delete_without_selected() {
        let result = IdentityUsersBehaviour::confirm_request(
            &Action::IdentityUserOp {
                key: crate::mode::IDENTITY_USER,
                op: crate::action::IdentityUserOp::Delete,
            },
            None,
        );
        assert!(result.is_none());
    }

    #[test]
    fn confirm_request_ignores_delete_for_other_resource() {
        let user = make_user("user-1", "test-user", true);
        let result = IdentityUsersBehaviour::confirm_request(
            &Action::IdentityUserOp {
                key: crate::mode::IDENTITY_GROUP,
                op: crate::action::IdentityUserOp::Delete,
            },
            Some(&user),
        );
        assert!(result.is_none());
    }

    #[test]
    fn confirm_request_returns_none_for_unrelated_action() {
        let user = make_user("user-1", "test-user", true);
        let result = IdentityUsersBehaviour::confirm_request(&Action::Tick, Some(&user));
        assert!(result.is_none());
    }

    #[test]
    fn filter_carry_action_show_credentials_with_selected() {
        let user = make_user("user-1", "test-user", true);
        let actions = IdentityUsersBehaviour::filter_carry_action(
            &Action::ShowResource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
            Some(&user),
            &cloud_types::IdentityUserList::default(),
        );
        assert_eq!(actions.len(), 2);
        assert!(matches!(
            actions[0],
            Action::Mode {
                mode: Mode::Resource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
                stack: true
            }
        ));
        assert!(matches!(
            actions[1],
            Action::SetIdentityApplicationCredentialListFilters(_)
        ));
    }

    #[test]
    fn filter_carry_action_show_credentials_without_selected() {
        let actions = IdentityUsersBehaviour::filter_carry_action(
            &Action::ShowResource(crate::mode::IDENTITY_APPLICATION_CREDENTIAL),
            None,
            &cloud_types::IdentityUserList::default(),
        );
        assert!(actions.is_empty());
    }

    #[test]
    fn filter_carry_action_ignores_show_resource_for_other_key() {
        let user = make_user("user-1", "test-user", true);
        let actions = IdentityUsersBehaviour::filter_carry_action(
            &Action::ShowResource(crate::mode::IDENTITY_USER),
            Some(&user),
            &cloud_types::IdentityUserList::default(),
        );
        assert!(actions.is_empty());
    }

    #[test]
    fn filter_carry_action_returns_empty_for_unrelated() {
        let user = make_user("user-1", "test-user", true);
        let actions = IdentityUsersBehaviour::filter_carry_action(
            &Action::Tick,
            Some(&user),
            &cloud_types::IdentityUserList::default(),
        );
        assert!(actions.is_empty());
    }

    #[test]
    fn handle_mutation_response_delete() {
        let del = crate::cloud_worker::identity::v3::IdentityUserDeleteBuilder::default()
            .id("user-1".into())
            .build()
            .unwrap();
        let request = ApiRequest::from(cloud_types::IdentityUserApiRequest::Delete(Box::new(del)));
        let data = serde_json::json!({});
        let result = IdentityUsersBehaviour::handle_mutation_response(&request, &data);
        let muts = result.unwrap();
        assert_eq!(muts.len(), 1);
        if let Mutation::DeleteRow(found_id) = &muts[0] {
            assert_eq!(found_id, "user-1");
        } else {
            panic!("Expected DeleteRow mutation");
        }
    }

    #[test]
    fn handle_mutation_response_set() {
        let set_req = crate::cloud_worker::identity::v3::IdentityUserSetBuilder::default()
            .id("user-1".into())
            .user(
                crate::cloud_worker::identity::v3::user::set::UserBuilder::default()
                    .enabled(false)
                    .build()
                    .unwrap(),
            )
            .build()
            .unwrap();
        let request = ApiRequest::from(cloud_types::IdentityUserApiRequest::Set(Box::new(set_req)));
        let data = serde_json::json!({ "id": "user-1", "name": "test" });
        let result = IdentityUsersBehaviour::handle_mutation_response(&request, &data);
        assert!(matches!(result, Some(ref muts) if muts.len() == 1));
        if let Some(ref muts) = result {
            if let Mutation::UpdateRow(found_id, _) = &muts[0] {
                assert_eq!(found_id, "user-1");
            } else {
                panic!("Expected UpdateRow mutation");
            }
        }
    }

    #[test]
    fn handle_mutation_response_non_matching() {
        let filter = cloud_types::IdentityUserList::default();
        let request = IdentityUsersBehaviour::request_from_filter(&filter);
        let data = serde_json::json!({ "id": "user-1" });
        let result = IdentityUsersBehaviour::handle_mutation_response(&request, &data);
        assert!(result.is_none());
    }
}
