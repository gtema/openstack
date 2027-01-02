# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.24.1](https://github.com/gtema/openstack/compare/openstack-sdk-auth-core-v0.24.0...openstack-sdk-auth-core-v0.24.1) - 2027-01-02

### Other

- update Cargo.toml dependencies

## [0.24.0](https://github.com/gtema/openstack/compare/openstack-sdk-auth-core-v0.23.0...openstack-sdk-auth-core-v0.24.0) - 2026-12-07

### Added

- *(config)* Add contexts.yaml support ([#2135](https://github.com/gtema/openstack/pull/2135))

### Fixed

- *(test)* Run auth-helper cmd test on linux only ([#2160](https://github.com/gtema/openstack/pull/2160))

### Other

- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))
- [**breaking**] Replace chrono with jiff ([#2132](https://github.com/gtema/openstack/pull/2132))

## [0.23.0](https://github.com/gtema/openstack/compare/openstack-sdk-auth-core-v0.22.7...openstack-sdk-auth-core-v0.23.0) - 2026-11-12

### Added

- *(sdk)* Split CloudConfig to public and secure ([#2021](https://github.com/gtema/openstack/pull/2021))

## [0.22.7](https://github.com/gtema/openstack/compare/openstack-sdk-auth-core-v0.22.6...openstack-sdk-auth-core-v0.22.7) - 2026-09-07

### Added

- Add fuzz more targets ([#1905](https://github.com/gtema/openstack/pull/1905))
- *(state)* Add file locking to auth cache ([#1793](https://github.com/gtema/openstack/pull/1793))

### Fixed

- Stop infinite recursion in AuthHelper blanket impls ([#1965](https://github.com/gtema/openstack/pull/1965))
- *(sdk)* Call anchor_plugins() unconditionally in new_impl ([#1856](https://github.com/gtema/openstack/pull/1856))
- *(auth-core)* Improve auth-core quality ([#1794](https://github.com/gtema/openstack/pull/1794))

### Other

- *(sdk)* Move Dialoguer AuthHelper to auth-core ([#1865](https://github.com/gtema/openstack/pull/1865))
- Improve auth plugins ([#1796](https://github.com/gtema/openstack/pull/1796))

## [0.22.6](https://github.com/gtema/openstack/compare/openstack-sdk-auth-core-v0.22.5...openstack-sdk-auth-core-v0.22.6) - 2026-06-01

### Other

- Upgrade dependencies ([#1778](https://github.com/gtema/openstack/pull/1778))
