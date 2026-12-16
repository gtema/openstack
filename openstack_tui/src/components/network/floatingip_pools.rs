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

pub struct NetworkFloatingipPoolsBehaviour;

impl ResourceBehaviour for NetworkFloatingipPoolsBehaviour {
    type Filter = cloud_types::NetworkFloatingipPoolList;

    fn view_key() -> &'static str {
        super::generated::floatingip_pool::Generated::view_key()
    }
    fn title() -> &'static str {
        "Floating IP Pools"
    }
    fn mode() -> Mode {
        super::generated::floatingip_pool::Generated::mode()
    }
    fn request_from_filter(filter: &Self::Filter) -> ApiRequest {
        super::generated::floatingip_pool::Generated::request_from_filter(filter)
    }
    fn matches_request(request: &ApiRequest) -> bool {
        super::generated::floatingip_pool::Generated::matches_request(request)
    }
    fn handle_set_filter_action(action: &Action) -> Option<Self::Filter> {
        super::generated::floatingip_pool::Generated::handle_set_filter_action(action)
    }
    /// Neutron ignores `network_id`, `subnet_id`, `project_id` and `cidr` query parameters of
    /// `/floatingip_pools` and always returns all pools, so apply them here.
    fn filter_response(
        filter: &Self::Filter,
        data: Vec<serde_json::Value>,
    ) -> Vec<serde_json::Value> {
        let wanted = [
            ("network_id", &filter.network_id),
            ("subnet_id", &filter.subnet_id),
            ("project_id", &filter.project_id),
            ("cidr", &filter.cidr),
        ];
        data.into_iter()
            .filter(|pool| {
                wanted.iter().all(|(field, value)| {
                    value.as_deref().is_none_or(|value| {
                        pool.get(*field).and_then(|v| v.as_str()) == Some(value)
                    })
                })
            })
            .collect()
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
            && let Some(id) = get_str(sel, "/network_id")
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
        if *key == crate::mode::NETWORK_SUBNET
            && let Some(id) = get_str(sel, "/subnet_id")
        {
            return vec![
                Action::Mode {
                    mode: Mode::Resource(crate::mode::NETWORK_SUBNET),
                    stack: true,
                },
                Action::SetNetworkSubnetListFilters(cloud_types::NetworkSubnetList {
                    id: Some(id.to_string()),
                    ..Default::default()
                }),
            ];
        }
        Vec::new()
    }
}

pub type NetworkFloatingipPools = GenericResourceView<'static, NetworkFloatingipPoolsBehaviour>;

#[cfg(test)]
mod tests {
    use super::*;

    fn make_pool() -> serde_json::Value {
        serde_json::json!({
            "network_id": "net-1",
            "subnet_id": "subnet-1",
            "cidr": "10.0.0.0/24"
        })
    }

    #[test]
    fn view_key_and_title() {
        assert_eq!(
            NetworkFloatingipPoolsBehaviour::view_key(),
            "network.floatingip_pool"
        );
        assert_eq!(
            NetworkFloatingipPoolsBehaviour::title(),
            "Floating IP Pools"
        );
        assert_eq!(
            NetworkFloatingipPoolsBehaviour::mode(),
            Mode::Resource(crate::mode::NETWORK_FLOATINGIP_POOL)
        );
    }

    #[test]
    fn request_from_filter_matches_request() {
        let request = NetworkFloatingipPoolsBehaviour::request_from_filter(&Default::default());
        assert!(matches!(
            request,
            ApiRequest::Network(cloud_types::NetworkApiRequest::FloatingipPool(ref boxreq))
            if matches!(**boxreq, cloud_types::NetworkFloatingipPoolApiRequest::List(_))
        ));
        assert!(NetworkFloatingipPoolsBehaviour::matches_request(&request));
    }

    #[test]
    fn matches_request_returns_false_for_unrelated() {
        let req = ApiRequest::Network(cloud_types::NetworkApiRequest::Network(Box::new(
            cloud_types::NetworkNetworkApiRequest::List(Box::default()),
        )));
        assert!(!NetworkFloatingipPoolsBehaviour::matches_request(&req));
    }

    #[test]
    fn handle_set_filter_action() {
        let action = Action::SetNetworkFloatingipPoolListFilters(Default::default());
        assert!(NetworkFloatingipPoolsBehaviour::handle_set_filter_action(&action).is_some());
        assert!(NetworkFloatingipPoolsBehaviour::handle_set_filter_action(&Action::Tick).is_none());
    }

    #[test]
    fn carry_to_network() {
        let pool = make_pool();
        let actions = NetworkFloatingipPoolsBehaviour::filter_carry_action(
            &Action::ShowResource(crate::mode::NETWORK_NETWORK),
            Some(&pool),
            &Default::default(),
        );
        assert_eq!(actions.len(), 2);
        assert!(matches!(
            &actions[1],
            Action::SetNetworkNetworkListFilters(f) if f.id.as_deref() == Some("net-1")
        ));
    }

    #[test]
    fn carry_to_subnet() {
        let pool = make_pool();
        let actions = NetworkFloatingipPoolsBehaviour::filter_carry_action(
            &Action::ShowResource(crate::mode::NETWORK_SUBNET),
            Some(&pool),
            &Default::default(),
        );
        assert_eq!(actions.len(), 2);
        assert!(matches!(
            &actions[1],
            Action::SetNetworkSubnetListFilters(f) if f.id.as_deref() == Some("subnet-1")
        ));
    }

    #[test]
    fn filter_response_applies_client_side_filters() {
        let pools = vec![
            serde_json::json!({"network_id": "net-1", "subnet_id": "sub-1", "cidr": "10.0.0.0/24"}),
            serde_json::json!({"network_id": "net-1", "subnet_id": "sub-2", "cidr": "10.0.1.0/24"}),
            serde_json::json!({"network_id": "net-2", "subnet_id": "sub-3", "cidr": "10.0.2.0/24"}),
        ];
        let by = |filter: cloud_types::NetworkFloatingipPoolList| {
            NetworkFloatingipPoolsBehaviour::filter_response(&filter, pools.clone())
        };

        assert_eq!(by(Default::default()).len(), 3);
        assert_eq!(
            by(cloud_types::NetworkFloatingipPoolList {
                network_id: Some("net-1".into()),
                ..Default::default()
            })
            .len(),
            2
        );
        let one = by(cloud_types::NetworkFloatingipPoolList {
            network_id: Some("net-1".into()),
            subnet_id: Some("sub-2".into()),
            ..Default::default()
        });
        assert_eq!(one.len(), 1);
        assert_eq!(one[0]["subnet_id"], "sub-2");
        assert!(
            by(cloud_types::NetworkFloatingipPoolList {
                subnet_id: Some("missing".into()),
                ..Default::default()
            })
            .is_empty()
        );
    }

    #[test]
    fn carry_without_selection_is_empty() {
        assert!(
            NetworkFloatingipPoolsBehaviour::filter_carry_action(
                &Action::ShowResource(crate::mode::NETWORK_NETWORK),
                None,
                &Default::default(),
            )
            .is_empty()
        );
    }
}
