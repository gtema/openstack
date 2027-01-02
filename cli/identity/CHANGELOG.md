# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.0](https://github.com/gtema/openstack/compare/openstack-cli-identity-v0.15.0...openstack-cli-identity-v0.16.0) - 2027-01-02

### Fixed

- Regenerate list command titles ([#2348](https://github.com/gtema/openstack/pull/2348))
- Regenerate integer ID and role imply fixes ([#2346](https://github.com/gtema/openstack/pull/2346))
- *(rust-cli)* Output map of list call as object ([#2324](https://github.com/gtema/openstack/pull/2324))

## [0.15.0](https://github.com/gtema/openstack/compare/openstack-cli-identity-v0.14.0...openstack-cli-identity-v0.15.0) - 2026-12-07

### Fixed

- Delete commands don't expect body ([#2194](https://github.com/gtema/openstack/pull/2194))

### Other

- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))

## [0.14.0](https://github.com/gtema/openstack/compare/openstack-cli-identity-v0.13.8...openstack-cli-identity-v0.14.0) - 2026-11-12

### Added

- Use native ctap2 passkey authenticator ([#2116](https://github.com/gtema/openstack/pull/2116))
- Latest codegenerator content ([#2111](https://github.com/gtema/openstack/pull/2111))
- *(rust)* Roll out --wait to some resources ([#1998](https://github.com/gtema/openstack/pull/1998))
- Extend 'osc auth' commands ([#1990](https://github.com/gtema/openstack/pull/1990))

### Fixed

- *(rust)* Lowercase header names ([#1991](https://github.com/gtema/openstack/pull/1991))

### Other

- Bump webauthn to 0.6 ([#2085](https://github.com/gtema/openstack/pull/2085))

## [0.13.8](https://github.com/gtema/openstack/compare/openstack-cli-identity-v0.13.7...openstack-cli-identity-v0.13.8) - 2026-09-07

### Added

- Dispatch response schema per negotiated microversion ([#1907](https://github.com/gtema/openstack/pull/1907))
- Stream paginated list responses via iter_async ([#1885](https://github.com/gtema/openstack/pull/1885))
- *(sdk)* Start populating max_ver and min_ver ([#1881](https://github.com/gtema/openstack/pull/1881))
- Changes from adapted codegenerator templates ([#1879](https://github.com/gtema/openstack/pull/1879))
- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))
- *(cli)* Add service command version dispatch ([#1848](https://github.com/gtema/openstack/pull/1848))

### Other

- Stop use deprecated RawQuery/RawQueryAsync ([#1889](https://github.com/gtema/openstack/pull/1889))
- Temporarily disable keystone-rs cli ([#1831](https://github.com/gtema/openstack/pull/1831))
- Address clippy issues ([#1799](https://github.com/gtema/openstack/pull/1799))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-cli-identity-v0.1.0) - 2026-05-14

### Other

- Combine cli-core and cli-cmd into one folder ([#1761](https://github.com/gtema/openstack/pull/1761))
