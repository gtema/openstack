# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.0](https://github.com/gtema/openstack/compare/openstack-cli-placement-v0.15.0...openstack-cli-placement-v0.16.0) - 2027-01-02

### Added

- Add tokenless auth headers to openapi ([#2286](https://github.com/gtema/openstack/pull/2286))
- *(placement)* Wire remaining cli commands ([#2279](https://github.com/gtema/openstack/pull/2279))

### Fixed

- Regenerate list command titles ([#2348](https://github.com/gtema/openstack/pull/2348))
- Regenerate placement and compute fixes ([#2345](https://github.com/gtema/openstack/pull/2345))
- *(key-manager)* Fix CLI resource bugs ([#2343](https://github.com/gtema/openstack/pull/2343))
- *(rust-cli)* Allow nulling flat body fields ([#2339](https://github.com/gtema/openstack/pull/2339))
- *(rust-cli)* Output map of list call as object ([#2324](https://github.com/gtema/openstack/pull/2324))
- *(placement)* Regenerate placement ([#2243](https://github.com/gtema/openstack/pull/2243))

### Other

- *(placement)* Extract schemas and versions by introspection ([#2247](https://github.com/gtema/openstack/pull/2247))

## [0.15.0](https://github.com/gtema/openstack/compare/openstack-cli-placement-v0.14.0...openstack-cli-placement-v0.15.0) - 2026-12-07

### Added

- *(placement)* Add Root version path schema ([#2232](https://github.com/gtema/openstack/pull/2232))

### Other

- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))

## [0.13.8](https://github.com/gtema/openstack/compare/openstack-cli-placement-v0.13.7...openstack-cli-placement-v0.13.8) - 2026-09-07

### Added

- Dispatch response schema per negotiated microversion ([#1907](https://github.com/gtema/openstack/pull/1907))
- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))
- *(cli)* Add service command version dispatch ([#1848](https://github.com/gtema/openstack/pull/1848))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-cli-placement-v0.1.0) - 2026-05-14

### Other

- Combine cli-core and cli-cmd into one folder ([#1761](https://github.com/gtema/openstack/pull/1761))
