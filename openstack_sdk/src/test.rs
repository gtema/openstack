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
/// Utilities for testing `openstack_sdk` or resources based on the `openstack_sdk` in external
/// crates.
pub use openstack_sdk_core::test::*;

#[cfg(test)]
mod tests {
    //! End-to-end tests with mock identity/catalog service
    //!
    //! Tests exercise the full auth flow and corner cases including:
    //! - `new()` -> discovery -> auth -> catalog -> client
    //! - 401 re-authentication
    //! - Clone sharing after auth
    //! - Constructor failure paths

    #[cfg(all(feature = "sync", feature = "async"))]
    use httpmock::MockServer;
    #[cfg(all(feature = "sync", feature = "async"))]
    use reqwest::StatusCode;
    #[cfg(all(feature = "sync", feature = "async"))]
    use secrecy::ExposeSecret;

    #[cfg(all(feature = "sync", feature = "async"))]
    use openstack_sdk_core::api::{AsyncClient, Client};
    #[cfg(all(feature = "sync", feature = "async"))]
    use openstack_sdk_core::config::{Auth as ConfigAuth, CloudConfig};
    #[cfg(all(feature = "sync", feature = "async"))]
    use openstack_sdk_core::types::ServiceType;

    #[cfg(all(feature = "sync", feature = "async"))]
    use crate::AsyncOpenStack;
    #[cfg(all(feature = "sync", feature = "async"))]
    use crate::OpenStack;

    /// Shared helpers for mock identity setup.
    #[cfg(all(feature = "sync", feature = "async"))]
    mod helpers {
        use httpmock::MockServer;
        use openstack_sdk_core::config::{Auth as ConfigAuth, CloudConfig};
        use reqwest::StatusCode;
        use serde_json::json;
        pub fn mock_identity_catalog(server: &MockServer) {
            mock_identity_catalog_with_token(server, "test-token-from-catalog");
        }
        pub fn mock_identity_catalog_with_token(server: &MockServer, token: &str) {
            let base_url = server.base_url();
            server.mock(|when, then| {
                when.method(httpmock::Method::GET).path("/");
                then.status(StatusCode::OK).json_body(json!({
                    "versions": [{
                        "id": "v3", "status": "SUPPORTED",
                        "links": [{ "rel": "self", "href": format!("{base_url}/v3/") }]
                    }]
                }));
            });
            server.mock(|when, then| {
                when.method(httpmock::Method::GET).path("/v3/");
                then.status(StatusCode::OK).json_body(json!({
                    "versions": [{
                        "id": "v3", "status": "SUPPORTED",
                        "links": [{ "rel": "self", "href": format!("{base_url}/v3/") }]
                    }]
                }));
            });
            let expires =
                (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)).to_string();
            server.mock(|when, then| {
                when.method(httpmock::Method::POST).path("/v3/auth/tokens");
                then.status(StatusCode::CREATED)
                    .header("x-subject-token", token)
                    .json_body(json!({
                        "token": {
                            "id": "token-id", "expires_at": expires,
                            "project": { "id": "test-project", "name": "TestProject" },
                            "user": { "id": "test-user", "name": "test-user" },
                            "methods": ["password"], "audit_ids": ["audit-1"],
                            "catalog": [
                                { "type": "identity", "name": "keystone", "endpoints": [{
                                    "id": "identity-1", "url": format!("{}/v3", base_url),
                                    "region": "RegionOne", "interface": "public"
                                }] },
                                { "type": "compute", "name": "nova", "endpoints": [{
                                    "id": "compute-1", "url": format!("{}/v2.1", base_url),
                                    "region": "RegionOne", "interface": "public"
                                }] },
                                { "type": "network", "name": "neutron", "endpoints": [{
                                    "id": "network-1", "url": format!("{}/v2.0", base_url),
                                    "region": "RegionOne", "interface": "public"
                                }] }
                            ]
                        }
                    }));
            });
        }
        pub fn create_test_cloud_config(server: &MockServer) -> CloudConfig {
            let base_url = server.base_url();
            CloudConfig {
                auth: Some(ConfigAuth {
                    auth_url: Some(format!("{}/v3", base_url)),
                    username: Some("test-user".into()),
                    user_domain_name: Some("Default".into()),
                    password: Some("test-password".into()),
                    project_id: Some("test-project".into()),
                    ..Default::default()
                }),
                region_name: Some("RegionOne".into()),
                interface: Some("public".into()),
                // Never touch the on-disk auth/discovery cache (`~/.osc/<hash>`).
                // httpmock reuses pooled server ports, so consecutive tests get
                // the same `auth_url` and therefore the same cache hash; a token
                // or discovery doc persisted by one test would then satisfy a
                // later test and suppress the HTTP calls it asserts on. This is
                // why the suite is flaky under `cargo test` but not `nextest`
                // (one test per process, no predecessor to write the cache).
                auth_cache: Some(false),
                ..Default::default()
            }
        }
    }

    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_async_client_full_auth_flow() {
        let server = MockServer::start_async().await;

        helpers::mock_identity_catalog(&server);

        let config = helpers::create_test_cloud_config(&server);

        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("AsyncOpenStack client creation failed");

        // Verify auth token
        let token = client.get_auth_token();
        assert!(token.is_some(), "Auth token should be set");
        assert_eq!(token.unwrap().expose_secret(), "test-token-from-catalog");

        // Verify endpoint lookup for compute
        let ep = client
            .get_service_endpoint(&ServiceType::Compute, None)
            .await
            .expect("Compute endpoint lookup failed");

        assert!(
            ep.url_str().contains("v2.1"),
            "Compute endpoint should use v2.1"
        );

        // Verify endpoint lookup for network
        let net_ep = client
            .get_service_endpoint(&ServiceType::Network, None)
            .await
            .expect("Network endpoint lookup failed");

        assert!(
            net_ep.url_str().contains("v2.0"),
            "Network endpoint should use v2.0"
        );
    }

    #[cfg(all(feature = "sync", feature = "async"))]
    #[test]
    fn test_sync_client_full_auth_flow() {
        let server = MockServer::start();

        helpers::mock_identity_catalog(&server);

        let config = helpers::create_test_cloud_config(&server);

        let client = OpenStack::new(&config).expect("OpenStack client creation failed");

        // Verify auth token
        let token = client.get_auth_token();
        assert!(token.is_some(), "Auth token should be set");
        assert_eq!(token.unwrap().expose_secret(), "test-token-from-catalog");

        // Verify endpoint lookup for compute
        let ep = client
            .get_service_endpoint(&ServiceType::Compute, None)
            .expect("Compute endpoint lookup failed");

        assert!(
            ep.url_str().contains("v2.1"),
            "Compute endpoint should use v2.1"
        );
    }

    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_concurrent_requests_after_full_auth() {
        let server = MockServer::start_async().await;
        let base_url = server.base_url();

        helpers::mock_identity_catalog(&server);

        // Mock generic REST endpoint
        server.mock(|when, then| {
            when.method(httpmock::Method::GET).path_prefix("/v2.1/");
            then.status(StatusCode::OK)
                .body(r#"{"servers": [{"id": "server1", "name": "test-server"}]}"#);
        });

        let config = helpers::create_test_cloud_config(&server);

        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("AsyncOpenStack client creation failed");

        // Spawn 5 concurrent requests
        let futures = (0..5)
            .map(|i| {
                let client = client.clone();
                let base_url = base_url.clone();
                async move {
                    // Verify auth token is shared
                    assert_eq!(
                        client.get_auth_token().unwrap().expose_secret(),
                        "test-token-from-catalog"
                    );

                    // Verify endpoint lookup
                    let ep = client
                        .get_service_endpoint(&ServiceType::Compute, None)
                        .await
                        .unwrap();
                    assert!(ep.url_str().contains("v2.1"));

                    // Make REST call
                    let request = http::Request::builder()
                        .method(http::Method::GET)
                        .uri(format!("{}/v2.1/servers?i={}", base_url, i));

                    let result = client.rest_async(request, Vec::new()).await;
                    assert!(result.is_ok(), "REST call failed: {:?}", result);
                    assert_eq!(result.unwrap().status(), StatusCode::OK);
                }
            })
            .collect::<Vec<_>>();

        futures::future::join_all(futures).await;
    }

    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_auth_cache_reuse() {
        let server = MockServer::start_async().await;

        helpers::mock_identity_catalog(&server);

        let config = helpers::create_test_cloud_config(&server);

        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("AsyncOpenStack client creation failed");

        // First endpoint lookup
        let ep1 = client
            .get_service_endpoint(&ServiceType::Compute, None)
            .await
            .unwrap();

        // Second lookup should return same result
        let ep2 = client
            .get_service_endpoint(&ServiceType::Compute, None)
            .await
            .unwrap();

        assert_eq!(ep1.url_str(), ep2.url_str());

        // Auth token should remain consistent
        assert_eq!(
            client.get_auth_token().unwrap().expose_secret(),
            "test-token-from-catalog"
        );
    }

    /// Wiring test: a too-short `http_timeout` must make the connect fail
    /// with a client-side timeout, proving the builder's HTTP overrides
    /// actually reach the `reqwest::ClientBuilder`.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_builder_http_timeout_applies() {
        let server = MockServer::start_async().await;
        let base_url = server.base_url();

        server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/");
            then.status(StatusCode::OK)
                .delay(std::time::Duration::from_millis(200))
                .json_body(serde_json::json!({
                    "versions": [{
                        "id": "v3", "status": "SUPPORTED",
                        "links": [{ "rel": "self", "href": format!("{base_url}/v3/") }]
                    }]
                }));
        });

        let config = helpers::create_test_cloud_config(&server);

        let result = AsyncOpenStack::builder(&config)
            .http_timeout(std::time::Duration::from_millis(10))
            .connect()
            .await;

        assert!(
            result.is_err(),
            "connect should fail once the request timeout is shorter than the mocked delay"
        );
    }

    /// `AsyncOpenStackBuilder::disable_auth_cache` must take effect before
    /// `SessionContext::new` resolves the on-disk cache, not just stop future
    /// writes like the post-connect `disable_auth_cache()` setter does.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_builder_disable_auth_cache_async() {
        let server = MockServer::start_async().await;

        helpers::mock_identity_catalog(&server);

        let config = helpers::create_test_cloud_config(&server);

        let client = AsyncOpenStack::builder(&config)
            .disable_auth_cache(true)
            .connect()
            .await
            .expect("AsyncOpenStack client creation failed");

        assert!(
            client.get_auth_cache_file().is_none(),
            "on-disk auth cache should be disabled when requested via the builder"
        );
        assert_eq!(
            client.get_auth_token().unwrap().expose_secret(),
            "test-token-from-catalog"
        );
    }

    /// Sync facade counterpart of `test_builder_disable_auth_cache_async`.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[test]
    fn test_builder_disable_auth_cache_sync() {
        let server = MockServer::start();

        helpers::mock_identity_catalog(&server);

        let config = helpers::create_test_cloud_config(&server);

        let client = OpenStack::builder(&config)
            .disable_auth_cache(true)
            .build()
            .expect("OpenStack client creation failed");

        assert_eq!(
            client.get_auth_token().unwrap().expose_secret(),
            "test-token-from-catalog"
        );
    }

    /// Regression test for a bug where a scoped login (project requested by
    /// `project_id` only) triggered a *second*, redundant `POST
    /// /v3/auth/tokens` rescope call immediately after the first successful
    /// auth, because the requested scope (partial: id set, name `None`) was
    /// compared with `==` against the scope resolved from the full token
    /// response (id + name + domain all set). Since project_id-only configs
    /// never structurally equal the fully-populated resolved scope, this
    /// forced a network reauth on every single connect, defeating the auth
    /// cache. The fix uses `AuthTokenScope::matches()` (wildcard-aware)
    /// instead of strict equality.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_scoped_login_does_not_trigger_redundant_reauth() {
        let server = MockServer::start_async().await;
        let base_url = server.base_url();

        server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/");
            then.status(StatusCode::OK).json_body(serde_json::json!({
                "versions": [{
                    "id": "v3", "status": "SUPPORTED",
                    "links": [{ "rel": "self", "href": format!("{base_url}/v3/") }]
                }]
            }));
        });
        server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/v3/");
            then.status(StatusCode::OK).json_body(serde_json::json!({
                "versions": [{
                    "id": "v3", "status": "SUPPORTED",
                    "links": [{ "rel": "self", "href": format!("{base_url}/v3/") }]
                }]
            }));
        });

        let expires = (jiff::Timestamp::now() + jiff::SignedDuration::from_hours(1)).to_string();
        // Token response resolves to a *fully populated* scope (id + name +
        // domain), while the request config below only sets `project_id`.
        let token_mock = server.mock(|when, then| {
            when.method(httpmock::Method::POST).path("/v3/auth/tokens");
            then.status(StatusCode::CREATED)
                .header("x-subject-token", "test-token-scoped")
                .json_body(serde_json::json!({
                    "token": {
                        "id": "token-id", "expires_at": expires,
                        "project": {
                            "id": "test-project", "name": "TestProject",
                            "domain": { "id": "default", "name": "Default" }
                        },
                        "user": { "id": "test-user", "name": "test-user" },
                        "methods": ["password"], "audit_ids": ["audit-1"],
                        "catalog": [
                            { "type": "identity", "name": "keystone", "endpoints": [{
                                "id": "identity-1", "url": format!("{}/v3", base_url),
                                "region": "RegionOne", "interface": "public"
                            }] }
                        ]
                    }
                }));
        });

        let config = helpers::create_test_cloud_config(&server);

        let _client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("AsyncOpenStack client creation failed");

        assert_eq!(
            token_mock.calls_async().await,
            1,
            "scoped login must obtain the token in a single request; a second \
             hit means an unnecessary rescope reauth was triggered"
        );
    }

    /// Test 401 re-auth through the full  flow.
    ///
    /// Simulates a real-world scenario: token is valid at  time, but a subsequent
    /// API call returns 401, triggering automatic re-authentication.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_401_reauth_with_full_flow_async() {
        let server = MockServer::start_async().await;
        let base_url = server.base_url();

        helpers::mock_identity_catalog(&server);

        // Compute API: first call returns 401, second with new token returns 200.
        server.mock(|when, then| {
            when.method(httpmock::Method::GET)
                .path("/v2.1/resource")
                .header("X-Auth-Token", "test-token-from-catalog");
            then.status(StatusCode::UNAUTHORIZED)
                .body(r#"{"error": {"message": "Unauthorized"}, "message": "Unauthorized"}"#);
        });

        server.mock(|when, then| {
            when.method(httpmock::Method::GET)
                .path("/v2.1/resource")
                .header("X-Auth-Token", "test-token-from-catalog");
            then.status(StatusCode::OK).body(r#"{"result": "ok"}"#);
        });

        let config = helpers::create_test_cloud_config(&server);
        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("AsyncOpenStack client creation failed");

        let auth_token_before = client.get_auth_token();
        assert!(auth_token_before.is_some());

        let _result = client
            .rest_async(
                http::Request::builder()
                    .method(http::Method::GET)
                    .uri(format!("{}/v2.1/resource", base_url)),
                Vec::new(),
            )
            .await;

        let token_after = client.get_auth_token();
        assert!(token_after.is_some(), "Token should be set after re-auth");
        assert_eq!(
            token_after.unwrap().expose_secret(),
            "test-token-from-catalog"
        );
    }

    /// Test missing auth_url in constructor.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[test]
    fn test_missing_auth_url_fails() {
        let config = CloudConfig {
            auth: Some(ConfigAuth {
                ..Default::default()
            }),
            region_name: Some("RegionOne".into()),
            ..Default::default()
        };
        let result = OpenStack::new(&config);
        assert!(result.is_err(), "Missing auth_url should fail");
    }

    /// Test missing auth data in constructor.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[test]
    fn test_missing_auth_fails() {
        let config = CloudConfig {
            region_name: Some("RegionOne".into()),
            ..Default::default()
        };
        let result = OpenStack::new(&config);
        assert!(result.is_err(), "Missing auth should fail");
    }

    /// Test version discovery failure — identity server returns 404 on version discovery.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_version_discovery_404_fails() {
        let server = MockServer::start_async().await;
        let base_url = server.base_url();

        server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/");
            then.status(StatusCode::NOT_FOUND)
                .body(r#"{"error": {"message": "Not Found"}, "message": "Not Found"}"#);
        });

        let config = CloudConfig {
            auth: Some(ConfigAuth {
                auth_url: Some(format!("{}/v3", base_url)),
                username: Some("test-user".into()),
                user_domain_name: Some("Default".into()),
                password: Some("test-password".into()),
                project_id: Some("test-project".into()),
                ..Default::default()
            }),
            region_name: Some("RegionOne".into()),
            interface: Some("public".into()),
            // See `helpers::create_test_cloud_config`: a token/discovery doc
            // cached on disk by an earlier test sharing this port would make
            // `new()` succeed and defeat the assertion below.
            auth_cache: Some(false),
            ..Default::default()
        };

        let result = AsyncOpenStack::new(&config).await;
        assert!(result.is_err(), "Version discovery 404 should fail");
    }

    /// Test that cloning the client after  produces a working copy.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_clone_after_full_auth() {
        let server = MockServer::start_async().await;

        helpers::mock_identity_catalog(&server);

        let config = helpers::create_test_cloud_config(&server);
        let client = AsyncOpenStack::new(&config)
            .await
            .expect("AsyncOpenStack client creation failed");

        let clone = client.clone();

        let ep1 = client
            .get_service_endpoint(&ServiceType::Compute, None)
            .await
            .unwrap();
        let ep2 = clone
            .get_service_endpoint(&ServiceType::Compute, None)
            .await
            .unwrap();

        assert_eq!(ep1.url_str(), ep2.url_str());
        assert_eq!(
            client.get_auth_token().unwrap().expose_secret(),
            clone.get_auth_token().unwrap().expose_secret()
        );
    }

    /// Test that discover_service_endpoint + get_service_endpoint work without
    /// version discovery when auth catalog already provides the endpoint.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_endpoint_from_catalog_only() {
        let server = MockServer::start_async().await;

        helpers::mock_identity_catalog(&server);

        let config = helpers::create_test_cloud_config(&server);
        let client = AsyncOpenStack::new(&config)
            .await
            .expect("AsyncOpenStack client creation failed");

        let ep = client
            .get_service_endpoint(&ServiceType::Compute, None)
            .await
            .unwrap();
        assert!(ep.url_str().contains("v2.1"));

        let result = client
            .get_service_endpoint(&ServiceType::from("nonexistent"), None)
            .await;
        assert!(result.is_err(), "Unknown service type should fail");
    }

    /// Happy path: `revoke_current_token()` issues `DELETE /v3/auth/tokens`
    /// with a correctly-lowercased `x-subject-token` header carrying the
    /// current token, and reports success. Regression test for the header
    /// bug found in the generated `osc identity auth token delete` command
    /// (which never sets `X-Subject-Token` at all).
    #[cfg(all(feature = "sync", feature = "async", feature = "identity"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_revoke_current_token_async() {
        let server = MockServer::start_async().await;

        helpers::mock_identity_catalog(&server);

        let revoke_mock = server.mock(|when, then| {
            when.method(httpmock::Method::DELETE)
                .path("/v3/auth/tokens")
                .header("x-subject-token", "test-token-from-catalog");
            then.status(StatusCode::NO_CONTENT);
        });

        let config = helpers::create_test_cloud_config(&server);
        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("AsyncOpenStack client creation failed");

        let result = client.revoke_current_token().await;
        assert!(result.is_ok(), "revoke_current_token failed: {result:?}");
        assert!(result.unwrap());
        assert_eq!(revoke_mock.calls_async().await, 1);
        assert!(
            client.get_auth_token().is_none(),
            "in-memory token must be cleared after revoke"
        );
    }

    /// Sync-facade counterpart, matching the parity convention already
    /// established for other auth methods (see `test_builder_disable_auth_cache_sync`).
    #[cfg(all(feature = "sync", feature = "async", feature = "identity"))]
    #[test]
    fn test_revoke_current_token_sync() {
        let server = MockServer::start();

        helpers::mock_identity_catalog(&server);

        let revoke_mock = server.mock(|when, then| {
            when.method(httpmock::Method::DELETE)
                .path("/v3/auth/tokens")
                .header("x-subject-token", "test-token-from-catalog");
            then.status(StatusCode::NO_CONTENT);
        });

        let config = helpers::create_test_cloud_config(&server);
        let client = OpenStack::new(&config).expect("OpenStack client creation failed");

        let result = client.revoke_current_token();
        assert!(result.is_ok(), "revoke_current_token failed: {result:?}");
        assert!(result.unwrap());
        revoke_mock.assert();
        assert!(client.get_auth_token().is_none());
    }

    /// No cached token: `revoke_current_token()` is a no-op success and
    /// never hits the network.
    #[cfg(all(feature = "sync", feature = "async", feature = "identity"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_revoke_current_token_no_token() {
        let server = MockServer::start_async().await;

        let revoke_mock = server.mock(|when, then| {
            when.method(httpmock::Method::DELETE)
                .path("/v3/auth/tokens");
            then.status(StatusCode::NO_CONTENT);
        });

        let config = helpers::create_test_cloud_config(&server);
        let client =
            AsyncOpenStack::new_cache_only(&config).expect("cache-only client creation failed");
        assert!(client.get_auth_token().is_none());

        let result = client.revoke_current_token().await;
        assert!(result.is_ok());
        assert!(
            !result.unwrap(),
            "nothing to revoke should return Ok(false)"
        );
        assert_eq!(revoke_mock.calls_async().await, 0);
    }

    /// Keystone `404` (token already invalid/unknown) is treated as a soft
    /// success — the goal state ("this token is dead") already holds.
    #[cfg(all(feature = "sync", feature = "async", feature = "identity"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_revoke_current_token_404_is_soft_success() {
        let server = MockServer::start_async().await;

        helpers::mock_identity_catalog(&server);

        server.mock(|when, then| {
            when.method(httpmock::Method::DELETE)
                .path("/v3/auth/tokens");
            then.status(StatusCode::NOT_FOUND)
                .body(r#"{"error": {"message": "Not Found"}, "message": "Not Found"}"#);
        });

        let config = helpers::create_test_cloud_config(&server);
        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("AsyncOpenStack client creation failed");

        let result = client.revoke_current_token().await;
        assert!(result.is_ok(), "404 must be a soft success: {result:?}");
        assert!(result.unwrap());
        assert!(client.get_auth_token().is_none());
    }

    /// A hard Keystone error (`500`) is propagated as an error, but the
    /// local cache/in-memory token is still cleared — a token we just tried
    /// to kill must never be left cached as reusable.
    #[cfg(all(feature = "sync", feature = "async", feature = "identity"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_revoke_current_token_500_is_error_but_clears_cache() {
        let server = MockServer::start_async().await;

        helpers::mock_identity_catalog(&server);

        server.mock(|when, then| {
            when.method(httpmock::Method::DELETE)
                .path("/v3/auth/tokens");
            then.status(StatusCode::INTERNAL_SERVER_ERROR)
                .body(r#"{"error": {"message": "boom"}, "message": "boom"}"#);
        });

        let config = helpers::create_test_cloud_config(&server);
        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("AsyncOpenStack client creation failed");

        let result = client.revoke_current_token().await;
        assert!(result.is_err(), "500 must propagate as an error");
        assert!(
            client.get_auth_token().is_none(),
            "cache must be cleared even when the revoke call itself failed"
        );
    }

    /// Endpoint path carries no version prefix, the required major version is
    /// only known from `min_version` (i.e. keystone-ng `/v4` resources).
    #[cfg(all(feature = "sync", feature = "async"))]
    struct MinVersionOnly;

    #[cfg(all(feature = "sync", feature = "async"))]
    impl openstack_sdk_core::api::RestEndpoint for MinVersionOnly {
        fn method(&self) -> http::Method {
            http::Method::GET
        }

        fn endpoint(&self) -> std::borrow::Cow<'static, str> {
            "things".into()
        }

        fn service_type(&self) -> ServiceType {
            ServiceType::Identity
        }

        fn response_key(&self) -> Option<std::borrow::Cow<'static, str>> {
            Some("things".into())
        }

        fn min_version(&self) -> Option<openstack_sdk_core::types::ApiVersion> {
            Some(openstack_sdk_core::types::ApiVersion::new(4, 0))
        }
    }

    #[cfg(all(feature = "sync", feature = "async"))]
    impl openstack_sdk_core::api::Pageable for MinVersionOnly {}

    /// Identity root advertising both v3 and v4.
    #[cfg(all(feature = "sync", feature = "async"))]
    fn mock_identity_v3_v4(server: &MockServer) -> CloudConfig {
        let base_url = server.base_url();
        let version = |id: &str| {
            serde_json::json!({
                "id": id, "status": "stable",
                "links": [{ "rel": "self", "href": format!("{base_url}/{}/", &id[..2]) }]
            })
        };
        server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/");
            then.status(StatusCode::MULTIPLE_CHOICES)
                .json_body(serde_json::json!({
                    "versions": { "values": [version("v3.14"), version("v4.0")] }
                }));
        });
        helpers::mock_identity_catalog(server);
        let mut config = helpers::create_test_cloud_config(server);
        if let Some(auth) = config.auth.as_mut() {
            auth.auth_url = Some(base_url);
        }
        config
    }

    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_async_min_version_selects_endpoint_major_version() {
        use openstack_sdk_core::api::{Pagination, QueryAsync, ignore, paged, raw};

        let server = MockServer::start_async().await;
        let config = mock_identity_v3_v4(&server);
        let v4 = server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/v4/things");
            then.status(StatusCode::OK)
                .json_body(serde_json::json!({ "things": [] }));
        });
        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("client creation failed");

        let _: serde_json::Value = MinVersionOnly
            .query_async(&client)
            .await
            .expect("query must use v4");
        let _: () = ignore(MinVersionOnly)
            .query_async(&client)
            .await
            .expect("ignore must use v4");
        let _: http::Response<bytes::Bytes> = raw(MinVersionOnly)
            .query_async(&client)
            .await
            .expect("raw must use v4");
        let _: Vec<serde_json::Value> = paged(MinVersionOnly, Pagination::All)
            .query_async(&client)
            .await
            .expect("paged must use v4");

        assert_eq!(v4.calls_async().await, 4);
    }

    #[cfg(all(feature = "sync", feature = "async"))]
    #[test]
    fn test_sync_min_version_selects_endpoint_major_version() {
        use openstack_sdk_core::api::Query;

        let server = MockServer::start();
        let config = mock_identity_v3_v4(&server);
        let v4 = server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/v4/things");
            then.status(StatusCode::OK)
                .json_body(serde_json::json!({ "things": [] }));
        });
        let client = OpenStack::new(&config).expect("client creation failed");

        let _: serde_json::Value = MinVersionOnly.query(&client).expect("query must use v4");

        v4.assert();
    }

    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_missing_major_version_is_discovered_at_parent_url() {
        use openstack_sdk_core::api::QueryAsync;

        let server = MockServer::start_async().await;
        let mut config = mock_identity_v3_v4(&server);
        // `/v3/` only describes v3, v4 is only listed at the root
        if let Some(auth) = config.auth.as_mut() {
            auth.auth_url = Some(format!("{}/v3", server.base_url()));
        }
        let v4 = server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/v4/things");
            then.status(StatusCode::OK)
                .json_body(serde_json::json!({ "things": [] }));
        });
        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("client creation failed");

        let _: serde_json::Value = MinVersionOnly
            .query_async(&client)
            .await
            .expect("v4 must be discovered");

        v4.assert_async().await;
    }

    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_unavailable_major_version_keeps_known_endpoints() {
        use openstack_sdk_core::types::ApiVersion;

        let server = MockServer::start_async().await;
        helpers::mock_identity_catalog(&server);
        let config = helpers::create_test_cloud_config(&server);
        let client = AsyncOpenStack::new_with_authentication_helper(
            &config,
            crate::auth::auth_helper::Noop::default(),
            false,
        )
        .await
        .expect("client creation failed");

        let err = client
            .get_service_endpoint(&ServiceType::Identity, Some(&ApiVersion::new(4, 0)))
            .await
            .expect_err("cloud has no v4");
        assert!(err.to_string().contains("4.0"), "unexpected error: {err}");

        let ep = client
            .get_service_endpoint(&ServiceType::Identity, Some(&ApiVersion::new(3, 0)))
            .await
            .expect("v3 must still be known");
        assert!(ep.url_str().ends_with("/v3/"));
    }

    /// The parent document lists only v4: caching it must not make the next
    /// client lose v3.
    #[cfg(all(feature = "sync", feature = "async"))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn test_parent_discovery_keeps_cached_versions() {
        use openstack_sdk_core::api::QueryAsync;
        use openstack_sdk_core::types::ApiVersion;

        let server = MockServer::start_async().await;
        let base_url = server.base_url();
        server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/");
            then.status(StatusCode::MULTIPLE_CHOICES).json_body(
                serde_json::json!({ "versions": { "values": [{
                    "id": "v4.0", "status": "stable",
                    "links": [{ "rel": "self", "href": format!("{base_url}/v4/") }]
                }] } }),
            );
        });
        helpers::mock_identity_catalog(&server);
        server.mock(|when, then| {
            when.method(httpmock::Method::GET).path("/v4/things");
            then.status(StatusCode::OK)
                .json_body(serde_json::json!({ "things": [] }));
        });
        let mut config = helpers::create_test_cloud_config(&server);
        // The disk cache is the subject here: use credentials unique to this
        // run so that no other test (or earlier run) shares the cache file.
        config.auth_cache = Some(true);
        if let Some(auth) = config.auth.as_mut() {
            auth.username = Some(format!("cache-{}", jiff::Timestamp::now().as_nanosecond()));
        }

        for run in 0..2 {
            let client = AsyncOpenStack::new_with_authentication_helper(
                &config,
                crate::auth::auth_helper::Noop::default(),
                false,
            )
            .await
            .unwrap_or_else(|err| panic!("client creation failed in run {run}: {err}"));
            client
                .get_service_endpoint(&ServiceType::Identity, Some(&ApiVersion::new(3, 0)))
                .await
                .unwrap_or_else(|err| panic!("v3 is lost in run {run}: {err}"));
            let _: serde_json::Value = MinVersionOnly
                .query_async(&client)
                .await
                .unwrap_or_else(|err| panic!("v4 failed in run {run}: {err}"));
        }
    }
}
