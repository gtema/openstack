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
use crate::components::resource_behaviour::{GeneratedResourceBehaviour, ResourceBehaviour};
use crate::components::view_render::get_str;
use crate::mode::Mode;

/// Server-side page size used for listing.
const LIST_PAGE_SIZE: u32 = 50;

pub struct NetworkFloatingipsBehaviour;

impl ResourceBehaviour for NetworkFloatingipsBehaviour {
    type Filter = cloud_types::NetworkFloatingipList;

    fn view_key() -> &'static str {
        super::generated::floatingip::Generated::view_key()
    }
    fn title() -> &'static str {
        "Floating IPs"
    }
    fn mode() -> Mode {
        super::generated::floatingip::Generated::mode()
    }
    fn normalise_filter(mut filter: Self::Filter) -> Self::Filter {
        if filter.sort_key.is_none() {
            filter.sort_key = Some(Vec::from(["floating_ip_address".into()]));
            filter.sort_dir = Some(Vec::from(["asc".into()]));
        }
        if filter.limit.is_none() {
            filter.limit = Some(LIST_PAGE_SIZE);
        }
        filter
    }
    fn request_from_filter(filter: &Self::Filter) -> ApiRequest {
        super::generated::floatingip::Generated::request_from_filter(filter)
    }
    fn matches_request(request: &ApiRequest) -> bool {
        super::generated::floatingip::Generated::matches_request(request)
    }
    fn handle_set_filter_action(action: &Action) -> Option<Self::Filter> {
        super::generated::floatingip::Generated::handle_set_filter_action(action)
    }
    fn filter_carry_action(
        action: &Action,
        selected: Option<&serde_json::Value>,
        _filter: &Self::Filter,
    ) -> Vec<Action> {
        let (Action::ShowResource(key), Some(sel)) = (action, selected) else {
            return Vec::new();
        };
        if *key == crate::mode::NETWORK_NETWORK
            && let Some(id) = get_str(sel, "/floating_network_id")
        {
            return vec![
                Action::Mode {
                    mode: Mode::Resource(crate::mode::NETWORK_NETWORK),
                    stack: true,
                },
                Action::SetNetworkNetworkListFilters(cloud_types::NetworkNetworkList {
                    id: Some(id.to_string()),
                    ..Default::default()
                }),
            ];
        }
        if *key == crate::mode::NETWORK_ROUTER
            && let Some(id) = get_str(sel, "/router_id")
        {
            return vec![
                Action::Mode {
                    mode: Mode::Resource(crate::mode::NETWORK_ROUTER),
                    stack: true,
                },
                Action::SetNetworkRouterListFilters(cloud_types::NetworkRouterList {
                    id: Some(id.to_string()),
                    ..Default::default()
                }),
            ];
        }
        Vec::new()
    }
}

pub type NetworkFloatingips = GenericResourceView<'static, NetworkFloatingipsBehaviour>;

#[cfg(test)]
mod tests {
    use super::*;

    fn make_fip() -> serde_json::Value {
        serde_json::json!({
            "id": "fip-1",
            "floating_ip_address": "10.0.0.5",
            "floating_network_id": "net-1",
            "router_id": "router-1"
        })
    }

    #[test]
    fn view_key_and_title() {
        assert_eq!(
            NetworkFloatingipsBehaviour::view_key(),
            "network.floatingip"
        );
        assert_eq!(NetworkFloatingipsBehaviour::title(), "Floating IPs");
        assert_eq!(
            NetworkFloatingipsBehaviour::mode(),
            Mode::Resource(crate::mode::NETWORK_FLOATINGIP)
        );
    }

    #[test]
    fn normalise_filter_sets_defaults() {
        let norm = NetworkFloatingipsBehaviour::normalise_filter(Default::default());
        assert_eq!(
            norm.sort_key,
            Some(Vec::from(["floating_ip_address".into()]))
        );
        assert_eq!(norm.sort_dir, Some(Vec::from(["asc".into()])));
        assert_eq!(norm.limit, Some(50));
    }

    #[test]
    fn normalise_filter_preserves_existing() {
        let f = cloud_types::NetworkFloatingipList {
            sort_key: Some(Vec::from(["id".into()])),
            limit: Some(10),
            ..Default::default()
        };
        let norm = NetworkFloatingipsBehaviour::normalise_filter(f);
        assert_eq!(norm.sort_key, Some(Vec::from(["id".into()])));
        assert_eq!(norm.limit, Some(10));
    }

    #[test]
    fn request_from_filter_matches_request() {
        let request = NetworkFloatingipsBehaviour::request_from_filter(&Default::default());
        assert!(matches!(
            request,
            ApiRequest::Network(cloud_types::NetworkApiRequest::Floatingip(ref boxreq))
            if matches!(**boxreq, cloud_types::NetworkFloatingipApiRequest::List(_))
        ));
        assert!(NetworkFloatingipsBehaviour::matches_request(&request));
    }

    #[test]
    fn matches_request_returns_false_for_unrelated() {
        let req = ApiRequest::Network(cloud_types::NetworkApiRequest::Network(Box::new(
            cloud_types::NetworkNetworkApiRequest::List(Box::default()),
        )));
        assert!(!NetworkFloatingipsBehaviour::matches_request(&req));
    }

    #[test]
    fn handle_set_filter_action() {
        let action = Action::SetNetworkFloatingipListFilters(Default::default());
        assert!(NetworkFloatingipsBehaviour::handle_set_filter_action(&action).is_some());
        assert!(NetworkFloatingipsBehaviour::handle_set_filter_action(&Action::Tick).is_none());
    }

    #[test]
    fn carry_to_network() {
        let fip = make_fip();
        let actions = NetworkFloatingipsBehaviour::filter_carry_action(
            &Action::ShowResource(crate::mode::NETWORK_NETWORK),
            Some(&fip),
            &Default::default(),
        );
        assert_eq!(actions.len(), 2);
        assert!(matches!(
            actions[0],
            Action::Mode {
                mode: Mode::Resource(crate::mode::NETWORK_NETWORK),
                stack: true
            }
        ));
        assert!(matches!(
            &actions[1],
            Action::SetNetworkNetworkListFilters(f) if f.id.as_deref() == Some("net-1")
        ));
    }

    #[test]
    fn carry_to_router() {
        let fip = make_fip();
        let actions = NetworkFloatingipsBehaviour::filter_carry_action(
            &Action::ShowResource(crate::mode::NETWORK_ROUTER),
            Some(&fip),
            &Default::default(),
        );
        assert_eq!(actions.len(), 2);
        assert!(matches!(
            &actions[1],
            Action::SetNetworkRouterListFilters(f) if f.id.as_deref() == Some("router-1")
        ));
    }

    #[test]
    fn carry_without_router_or_selection_is_empty() {
        let fip = serde_json::json!({"id": "fip-1", "router_id": null});
        assert!(
            NetworkFloatingipsBehaviour::filter_carry_action(
                &Action::ShowResource(crate::mode::NETWORK_ROUTER),
                Some(&fip),
                &Default::default(),
            )
            .is_empty()
        );
        assert!(
            NetworkFloatingipsBehaviour::filter_carry_action(
                &Action::ShowResource(crate::mode::NETWORK_NETWORK),
                None,
                &Default::default(),
            )
            .is_empty()
        );
    }
}
