# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.25.0](https://github.com/gtema/openstack/compare/openstack-sdk-identity-v0.24.0...openstack-sdk-identity-v0.25.0) - 2027-01-02

### Other

- update Cargo.toml dependencies

## [0.24.0](https://github.com/gtema/openstack/compare/openstack-sdk-identity-v0.23.0...openstack-sdk-identity-v0.24.0) - 2026-12-07

### Added

- Add key-manager sdk/cli/types ([#2192](https://github.com/gtema/openstack/pull/2192))

### Other

- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))

## [0.23.0](https://github.com/gtema/openstack/compare/openstack-sdk-identity-v0.22.8...openstack-sdk-identity-v0.23.0) - 2026-11-12

### Added

- Latest codegenerator content ([#2111](https://github.com/gtema/openstack/pull/2111))

### Fixed

- *(rust)* Lowercase header names ([#1991](https://github.com/gtema/openstack/pull/1991))

## [0.22.8](https://github.com/gtema/openstack/compare/openstack-sdk-identity-v0.22.7...openstack-sdk-identity-v0.22.8) - 2026-09-07

### Added

- *(rust)* Emit BODY_SCHEMA const on request structs ([#1935](https://github.com/gtema/openstack/pull/1935))
- Stream paginated list responses via iter_async ([#1885](https://github.com/gtema/openstack/pull/1885))
- Start populating max_version for sdk ([#1883](https://github.com/gtema/openstack/pull/1883))
- *(sdk)* Start populating max_ver and min_ver ([#1881](https://github.com/gtema/openstack/pull/1881))
- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))

### Other

- Stop use deprecated RawQuery/RawQueryAsync ([#1889](https://github.com/gtema/openstack/pull/1889))

## [0.22.7](https://github.com/gtema/openstack/compare/openstack-sdk-identity-v0.1.0...openstack-sdk-identity-v0.22.7) - 2026-06-01

### Other

- *(ci)* Changes necessary for making initial release ([#1768](https://github.com/gtema/openstack/pull/1768))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-sdk-identity-v0.1.0) - 2026-05-14

### Added

- Start respecting MV response candidates ([#1744](https://github.com/gtema/openstack/pull/1744))

### Other

- Combine cli-core and cli-cmd into one folder ([#1761](https://github.com/gtema/openstack/pull/1761))
- Cleanup types split ([#1717](https://github.com/gtema/openstack/pull/1717))
- *(sdk)* Make sdk service impls standalone crates ([#1714](https://github.com/gtema/openstack/pull/1714))
- Split sdk crate into subcrates ([#1713](https://github.com/gtema/openstack/pull/1713))
