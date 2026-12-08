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

//! OpenStack API bindings
//!
//! This module provides implementation for the individual APIs as well as the necessary logic
//!
//! ## Query/QueryAsync trait
//!
//! API requests that return data should be invoked using [Query] or [QueryAsync] style.
//!
//! ```
//!    use openstack_sdk::api::QueryAsync;
//!    # use openstack_sdk::{AsyncOpenStack, config::ConfigFile, OpenStackError};
//!    # async fn func() -> Result<(), OpenStackError> {
//!    # let cfg = ConfigFile::new().unwrap();
//!    # let profile = cfg.get_cloud_config("devstack").unwrap().unwrap();
//!    # let client = AsyncOpenStack::new(&profile).await?;
//!    # let ep = openstack_sdk::api::compute::v2::flavor::get_20::Request::builder().build().unwrap();
//!    let data_raw: serde_json::Value = ep.query_async(&client).await?;
//!    # Ok(())
//!    # }
//! ```
//! ## Raw response combinator
//!
//! For cases where the raw HTTP response is needed (to inspect headers or
//! handle non-JSON bodies), use the [`raw`](fn@raw) combinator. It implements
//! the standard [Query]/[QueryAsync] trait and returns [http::Response<Bytes>].
//!
//! ```
//!    use openstack_sdk::api::{raw, QueryAsync};
//!    use http::Response;
//!    use bytes::Bytes;
//!    # use openstack_sdk::{AsyncOpenStack, config::ConfigFile, OpenStackError};
//!    # async fn func() -> Result<(), OpenStackError> {
//!    # let cfg = ConfigFile::new().unwrap();
//!    # let profile = cfg.get_cloud_config("devstack").unwrap().unwrap();
//!    # let client = AsyncOpenStack::new(&profile).await?;
//!    # let ep = openstack_sdk::api::compute::v2::flavor::get_20::Request::builder().build().unwrap();
//!    // let rsp: Response<Bytes> = raw(ep).query_async(&client).await?;
//!    // let rsp: Response<Bytes> = raw(ep).skip_error_check(true).query_async(&client).await?;
//!    # Ok(())
//!    # }
//! ```
//!
//! ## Find combinator
//!
//! Finding resource by `name` or `id` is possible using [`find`](fn@find) combinator. First a API
//! request to get resource directly by the identified (i.e. `flavors/<VALUE>`) is done. When it
//! returns positive data it is used as a find response. Otherwise list API call is invoked
//! (passing name filter parameter when available). Single operation return entry is used as find
//! result otherwise an error is returned. Only endpoints implementing
//! [`Findable`] trait support that.
//!
//! ```
//!    use openstack_sdk::api::QueryAsync;
//!    use openstack_sdk::api::find;
//!    # use openstack_sdk::{AsyncOpenStack, config::ConfigFile, OpenStackError};
//!    # use http::Response;
//!    # async fn func() -> Result<(), OpenStackError> {
//!    # let cfg = ConfigFile::new().unwrap();
//!    # let profile = cfg.get_cloud_config("devstack").unwrap().unwrap();
//!    # let client = AsyncOpenStack::new(&profile).await?;
//!    # let ep = openstack_sdk::api::compute::v2::flavor::find::Request::builder().build().unwrap();
//!    let data_raw: serde_json::Value = find(ep).query_async(&client).await?;
//!    # Ok(())
//!    # }
//! ```
//!
//! When identifier is clearly known to be `name` [`find`](fn@find_by_name) is more useful and is
//! saving unnecessary API roundtrip for attempting to query resource by the identifier and
//! immediately triggers listing operation.
//!
//! ```
//!    use openstack_sdk::api::QueryAsync;
//!    use openstack_sdk::api::find_by_name;
//!    # use openstack_sdk::{AsyncOpenStack, config::ConfigFile, OpenStackError};
//!    # use http::Response;
//!    # async fn func() -> Result<(), OpenStackError> {
//!    # let cfg = ConfigFile::new().unwrap();
//!    # let profile = cfg.get_cloud_config("devstack").unwrap().unwrap();
//!    # let client = AsyncOpenStack::new(&profile).await?;
//!    # let ep = openstack_sdk::api::compute::v2::flavor::find::Request::builder().build().unwrap();
//!    let data_raw: serde_json::Value = find_by_name(ep).query_async(&client).await?;
//!    # Ok(())
//!    # }
//! ```
//!
//! ## Pagination combinator
//!
//! Support for querying paginated resources is covered using [`paged`](fn@paged) combinator. The
//! endpoint must implement [`Pageable`] trait to support this combinator.
//!
//! ```
//!    use openstack_sdk::api::{QueryAsync, Pagination};
//!    use openstack_sdk::api::paged;
//!    # use openstack_sdk::{AsyncOpenStack, config::ConfigFile, OpenStackError};
//!    # async fn func() -> Result<(), OpenStackError> {
//!    # let cfg = ConfigFile::new().unwrap();
//!    # let profile = cfg.get_cloud_config("devstack").unwrap().unwrap();
//!    # let client = AsyncOpenStack::new(&profile).await?;
//!    # let ep = openstack_sdk::api::compute::v2::flavor::list_20::Request::builder().build().unwrap();
//!    let data: Vec<serde_json::Value> = paged(ep, Pagination::Limit(100))
//!        .query_async(&client)
//!        .await?;
//!    # Ok(())
//!    # }
//! ```
//!
//! ## Ignoring response combinator
//!
//! Some APIs natively do not return any response. Trying to use [Query]/[QueryAsync] trait on them
//! result in an error while casing the data. When API do not return any response or it is
//! explicitly uninteresting a [`ignore`](fn@ignore) combinator can be used. When API returned an
//! error it is properly thrown.
//!
//! ```
//!    use openstack_sdk::api::{ignore, QueryAsync};
//!    # use openstack_sdk::{AsyncOpenStack, config::ConfigFile, OpenStackError};
//!    # async fn func() -> Result<(), OpenStackError> {
//!    # let cfg = ConfigFile::new().unwrap();
//!    # let profile = cfg.get_cloud_config("devstack").unwrap().unwrap();
//!    # let client = AsyncOpenStack::new(&profile).await?;
//!    # let ep = openstack_sdk::api::compute::v2::flavor::delete::Request::builder().build().unwrap();
//!    ignore(ep).query_async(&client).await?;
//!    # Ok(())
//!    # }
//! ```
//!
#![allow(clippy::module_inception)]

pub use openstack_sdk_core::api::*;

mod client;
mod error;

#[cfg(feature = "accelerator")]
pub mod accelerator;
#[cfg(feature = "baremetal")]
pub mod baremetal;
#[cfg(feature = "block_storage")]
pub mod block_storage;
#[cfg(feature = "compute")]
pub mod compute;
#[cfg(feature = "container_infra")]
pub mod container_infrastructure_management;
#[cfg(feature = "dns")]
pub mod dns;
#[allow(dead_code)]
#[cfg(feature = "identity")]
pub mod identity;
#[allow(dead_code)]
#[cfg(feature = "image")]
pub mod image;
#[cfg(feature = "key_manager")]
pub mod key_manager;
#[cfg(feature = "load_balancer")]
pub mod load_balancer;
#[cfg(feature = "network")]
pub mod network;
#[cfg(feature = "object_store")]
pub mod object_store;
#[cfg(feature = "placement")]
pub mod placement;
#[cfg(feature = "resource_optimization")]
pub mod resource_optimization;
#[cfg(feature = "shared_file_system")]
pub mod shared_file_system;

pub use self::error::ApiError;
pub use self::error::BodyError;

pub use self::client::RestClient;
pub use openstack_sdk_core::api::Findable;

pub use self::rest_endpoint::RestEndpoint;
pub use self::rest_endpoint::check_response_error;

#[cfg(feature = "async")]
pub use self::client::AsyncClient;
#[cfg(feature = "sync")]
pub use self::client::Client;
#[cfg(feature = "sync")]
pub use self::query::Query;
#[cfg(feature = "async")]
pub use self::query::QueryAsync;

pub mod rest_endpoint_prelude;
