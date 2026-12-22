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

pub struct IdentityDomainsBehaviour;

impl ResourceBehaviour for IdentityDomainsBehaviour {
    type Filter = cloud_types::IdentityDomainList;

    fn view_key() -> &'static str {
        super::generated::domain::Generated::view_key()
    }
    fn title() -> &'static str {
        super::generated::domain::Generated::title()
    }
    fn mode() -> Mode {
        super::generated::domain::Generated::mode()
    }
    fn request_from_filter(filter: &Self::Filter) -> ApiRequest {
        super::generated::domain::Generated::request_from_filter(filter)
    }
    fn matches_request(request: &ApiRequest) -> bool {
        super::generated::domain::Generated::matches_request(request)
    }
    fn confirm_request(
        action: &Action,
        selected: Option<&serde_json::Value>,
    ) -> Option<ApiRequest> {
        if let Action::IdentityDomainOp {
            key,
            op: crate::action::IdentityDomainOp::FlipEnable,
        } = action
            && *key == Self::view_key()
        {
            let sel = selected?;
            let enabled = crate::components::view_render::get(sel, "/enabled")?.as_bool()?;
            let id = crate::components::view_render::get_str(sel, "/id")?;
            let body = crate::cloud_worker::identity::v3::domain::set::DomainBuilder::default()
                .enabled(!enabled)
                .build()
                .ok()?;
            let mut builder =
                crate::cloud_worker::identity::v3::IdentityDomainSetBuilder::default();
            builder.id(id.to_string()).domain(body);
            if let Some(name) = crate::components::view_render::get_str(sel, "/name") {
                builder.name(name.to_string());
            }
            Some(ApiRequest::from(
                cloud_types::IdentityDomainApiRequest::Set(Box::new(builder.build().ok()?)),
            ))
        } else {
            None
        }
    }
    fn handle_mutation_response(request: &ApiRequest, data: &Value) -> Option<Vec<Mutation>> {
        if let ApiRequest::Identity(cloud_types::IdentityApiRequest::Domain(req)) = request
            && let cloud_types::IdentityDomainApiRequest::Set(_) = &**req
            && let Some(id) = data.get("id").and_then(|v| v.as_str().map(String::from))
        {
            return Some(vec![Mutation::UpdateRow(id, data.clone())]);
        }
        None
    }
}

pub type IdentityDomains = GenericResourceView<'static, IdentityDomainsBehaviour>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cloud_worker::types::ConfirmableRequest;
    use crate::components::resource_behaviour::Mutation;
    use crate::components::resource_behaviour::ResourceBehaviour;

    #[test]
    fn view_key_title_and_list_request() {
        assert_eq!(IdentityDomainsBehaviour::view_key(), "identity.domain");
        assert_eq!(IdentityDomainsBehaviour::title(), "Domains");
        assert_eq!(
            IdentityDomainsBehaviour::mode(),
            Mode::Resource(crate::mode::IDENTITY_DOMAIN)
        );
        let request = IdentityDomainsBehaviour::request_from_filter(&Default::default());
        assert!(IdentityDomainsBehaviour::matches_request(&request));
    }

    fn flip(key: crate::mode::ViewKey) -> Action {
        Action::IdentityDomainOp {
            key,
            op: crate::action::IdentityDomainOp::FlipEnable,
        }
    }

    fn confirm_message(enabled: bool) -> Option<String> {
        let row = serde_json::json!({ "id": "id-1", "name": "foo", "enabled": enabled });
        IdentityDomainsBehaviour::confirm_request(&flip(crate::mode::IDENTITY_DOMAIN), Some(&row))
            .and_then(|req| req.get_confirm_message())
    }

    #[test]
    fn confirm_request_disables_enabled_domain() {
        assert_eq!(
            confirm_message(true).as_deref(),
            Some("Disable Identity Domain foo ?")
        );
    }

    #[test]
    fn confirm_request_enables_disabled_domain() {
        assert_eq!(
            confirm_message(false).as_deref(),
            Some("Enable Identity Domain foo ?")
        );
    }

    #[test]
    fn flip_enable_is_never_sent_without_confirmation() {
        let row = serde_json::json!({ "id": "id-1", "enabled": true });
        assert!(
            IdentityDomainsBehaviour::action_to_request(
                &flip(crate::mode::IDENTITY_DOMAIN),
                Some(&row)
            )
            .is_none()
        );
    }

    #[test]
    fn confirm_request_needs_selection_state_and_own_key() {
        let action = flip(crate::mode::IDENTITY_DOMAIN);
        assert!(IdentityDomainsBehaviour::confirm_request(&action, None).is_none());
        let no_state = serde_json::json!({ "id": "id-1" });
        assert!(IdentityDomainsBehaviour::confirm_request(&action, Some(&no_state)).is_none());
        let row = serde_json::json!({ "id": "id-1", "enabled": true });
        assert!(
            IdentityDomainsBehaviour::confirm_request(
                &flip(crate::mode::IDENTITY_USER),
                Some(&row)
            )
            .is_none()
        );
    }

    #[test]
    fn handle_mutation_response_updates_row_on_set() {
        let row = serde_json::json!({ "id": "id-1", "enabled": true });
        let request = IdentityDomainsBehaviour::confirm_request(
            &flip(crate::mode::IDENTITY_DOMAIN),
            Some(&row),
        )
        .unwrap();
        let data = serde_json::json!({ "id": "id-1", "enabled": false });
        let mutations =
            IdentityDomainsBehaviour::handle_mutation_response(&request, &data).unwrap();
        assert!(matches!(
            mutations.as_slice(),
            [Mutation::UpdateRow(id, value)] if id == "id-1" && value == &data
        ));
    }
}
