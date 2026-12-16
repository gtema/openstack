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
use crate::mode::Mode;

/// Server-side page size used for listing.
const LIST_PAGE_SIZE: u32 = 50;

pub struct NetworkSubnetsBehaviour;

impl ResourceBehaviour for NetworkSubnetsBehaviour {
    type Filter = cloud_types::NetworkSubnetList;

    fn view_key() -> &'static str {
        super::generated::subnet::Generated::view_key()
    }
    fn title() -> &'static str {
        super::generated::subnet::Generated::title()
    }
    fn mode() -> Mode {
        super::generated::subnet::Generated::mode()
    }
    fn normalise_filter(mut filter: Self::Filter) -> Self::Filter {
        if filter.sort_key.is_none() {
            filter.sort_key = Some(Vec::from(["name".into()]));
            filter.sort_dir = Some(Vec::from(["asc".into()]));
        }
        // Small server-side pages let the first rows show up quickly
        // while the remaining pages are still being fetched.
        if filter.limit.is_none() {
            filter.limit = Some(LIST_PAGE_SIZE);
        }
        filter
    }
    fn request_from_filter(filter: &Self::Filter) -> ApiRequest {
        super::generated::subnet::Generated::request_from_filter(filter)
    }
    fn matches_request(request: &ApiRequest) -> bool {
        super::generated::subnet::Generated::matches_request(request)
    }
    fn handle_set_filter_action(action: &Action) -> Option<Self::Filter> {
        super::generated::subnet::Generated::handle_set_filter_action(action)
    }
    fn filter_carry_action(
        action: &Action,
        selected: Option<&serde_json::Value>,
        _filter: &Self::Filter,
    ) -> Vec<Action> {
        if let Action::ShowResource(key) = action
            && *key == crate::mode::NETWORK_FLOATINGIP_POOL
            && let Some(id) =
                selected.and_then(|s| crate::components::view_render::get_str(s, "/id"))
        {
            return vec![
                Action::Mode {
                    mode: Mode::Resource(crate::mode::NETWORK_FLOATINGIP_POOL),
                    stack: true,
                },
                Action::SetNetworkFloatingipPoolListFilters(
                    cloud_types::NetworkFloatingipPoolList {
                        subnet_id: Some(id.to_string()),
                        ..Default::default()
                    },
                ),
            ];
        }
        Vec::new()
    }
}

pub type NetworkSubnets = GenericResourceView<'static, NetworkSubnetsBehaviour>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::resource_behaviour::ResourceBehaviour;

    #[test]
    fn view_key_and_title() {
        assert_eq!(NetworkSubnetsBehaviour::view_key(), "network.subnet");
        assert_eq!(NetworkSubnetsBehaviour::title(), "Subnets");
        assert_eq!(
            NetworkSubnetsBehaviour::mode(),
            Mode::Resource(crate::mode::NETWORK_SUBNET)
        );
    }

    #[test]
    fn normalise_filter_sets_defaults() {
        let filter = cloud_types::NetworkSubnetList::default();
        let norm = NetworkSubnetsBehaviour::normalise_filter(filter);
        assert_eq!(norm.sort_key, Some(Vec::from(["name".into()])));
        assert_eq!(norm.sort_dir, Some(Vec::from(["asc".into()])));
    }

    #[test]
    fn normalise_filter_sets_default_limit() {
        let norm =
            NetworkSubnetsBehaviour::normalise_filter(cloud_types::NetworkSubnetList::default());
        assert_eq!(norm.limit, Some(50));
    }

    #[test]
    fn normalise_filter_preserves_user_limit() {
        let f = cloud_types::NetworkSubnetList {
            limit: Some(10),
            ..Default::default()
        };
        let norm = NetworkSubnetsBehaviour::normalise_filter(f);
        assert_eq!(norm.limit, Some(10));
    }

    #[test]
    fn normalise_filter_preserves_existing() {
        let f = cloud_types::NetworkSubnetList {
            sort_key: Some(Vec::from(["id".into()])),
            ..Default::default()
        };
        let norm = NetworkSubnetsBehaviour::normalise_filter(f);
        assert_eq!(norm.sort_key, Some(Vec::from(["id".into()])));
    }

    #[test]
    fn request_from_filter_creates_list_request() {
        let filter = cloud_types::NetworkSubnetList::default();
        let request = NetworkSubnetsBehaviour::request_from_filter(&filter);
        assert!(matches!(
            request,
            ApiRequest::Network(cloud_types::NetworkApiRequest::Subnet(boxreq))
            if matches!(*boxreq, cloud_types::NetworkSubnetApiRequest::List(_))
        ));
    }

    #[test]
    fn matches_request_returns_true_for_list() {
        let filter = cloud_types::NetworkSubnetList::default();
        let request = NetworkSubnetsBehaviour::request_from_filter(&filter);
        assert!(NetworkSubnetsBehaviour::matches_request(&request));
    }

    #[test]
    fn matches_request_returns_false_for_unrelated() {
        let req = ApiRequest::Network(cloud_types::NetworkApiRequest::Network(Box::new(
            crate::cloud_worker::types::NetworkNetworkApiRequest::List(Box::default()),
        )));
        assert!(!NetworkSubnetsBehaviour::matches_request(&req));
    }

    #[test]
    fn handle_set_filter_action_returns_filter() {
        let filter = cloud_types::NetworkSubnetList::default();
        let action = Action::SetNetworkSubnetListFilters(filter);
        let result = NetworkSubnetsBehaviour::handle_set_filter_action(&action);
        assert!(result.is_some());
    }

    #[test]
    fn filter_carry_action_show_pools() {
        let subnet = serde_json::json!({"id": "subnet-1", "name": "s"});
        let actions = NetworkSubnetsBehaviour::filter_carry_action(
            &Action::ShowResource(crate::mode::NETWORK_FLOATINGIP_POOL),
            Some(&subnet),
            &cloud_types::NetworkSubnetList::default(),
        );
        assert_eq!(actions.len(), 2);
        assert!(matches!(
            &actions[1],
            Action::SetNetworkFloatingipPoolListFilters(f)
            if f.subnet_id.as_deref() == Some("subnet-1")
        ));
        assert!(
            NetworkSubnetsBehaviour::filter_carry_action(
                &Action::ShowResource(crate::mode::NETWORK_FLOATINGIP_POOL),
                None,
                &cloud_types::NetworkSubnetList::default(),
            )
            .is_empty()
        );
    }

    #[test]
    fn handle_set_filter_action_returns_none_for_unrelated() {
        let result = NetworkSubnetsBehaviour::handle_set_filter_action(&Action::Tick);
        assert!(result.is_none());
    }
}
