# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.25.0](https://github.com/gtema/openstack/compare/openstack-sdk-image-v0.24.0...openstack-sdk-image-v0.25.0) - 2027-01-02

### Fixed

- *(rust-sdk)* Unwrap status pointer for --wait ([#2320](https://github.com/gtema/openstack/pull/2320))
- *(glance)* vendored schemas ([#2276](https://github.com/gtema/openstack/pull/2276))

### Other

- *(cli)* Add image functional tests ([#2333](https://github.com/gtema/openstack/pull/2333))
- *(image)* Regenerate image ([#2250](https://github.com/gtema/openstack/pull/2250))

## [0.24.0](https://github.com/gtema/openstack/compare/openstack-sdk-image-v0.23.0...openstack-sdk-image-v0.24.0) - 2026-12-07

### Added

- Treat image stage and import as image actions ([#2211](https://github.com/gtema/openstack/pull/2211))

### Fixed

- Glance image import/stage and vendored tasks schemas ([#2202](https://github.com/gtema/openstack/pull/2202))

### Other

- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))

## [0.23.0](https://github.com/gtema/openstack/compare/openstack-sdk-image-v0.22.8...openstack-sdk-image-v0.23.0) - 2026-11-12

### Added

- *(rust)* Roll out --wait to some resources ([#1998](https://github.com/gtema/openstack/pull/1998))

## [0.22.8](https://github.com/gtema/openstack/compare/openstack-sdk-image-v0.22.7...openstack-sdk-image-v0.22.8) - 2026-09-07

### Added

- *(rust)* Emit BODY_SCHEMA const on request structs ([#1935](https://github.com/gtema/openstack/pull/1935))
- Implement "waitable" interface for rust ([#1929](https://github.com/gtema/openstack/pull/1929))
- Start populating max_version for sdk ([#1883](https://github.com/gtema/openstack/pull/1883))
- *(sdk)* Start populating max_ver and min_ver ([#1881](https://github.com/gtema/openstack/pull/1881))
- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))

## [0.22.7](https://github.com/gtema/openstack/compare/openstack-sdk-image-v0.1.0...openstack-sdk-image-v0.22.7) - 2026-06-01

### Other

- *(ci)* Changes necessary for making initial release ([#1768](https://github.com/gtema/openstack/pull/1768))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-sdk-image-v0.1.0) - 2026-05-14

### Other

- Combine cli-core and cli-cmd into one folder ([#1761](https://github.com/gtema/openstack/pull/1761))
- Cleanup types split ([#1717](https://github.com/gtema/openstack/pull/1717))
- *(sdk)* Make sdk service impls standalone crates ([#1714](https://github.com/gtema/openstack/pull/1714))
- Split sdk crate into subcrates ([#1713](https://github.com/gtema/openstack/pull/1713))
