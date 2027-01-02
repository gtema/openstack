# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.25.0](https://github.com/gtema/openstack/compare/openstack-types-network-v0.24.0...openstack-types-network-v0.25.0) - 2027-01-02

### Fixed

- *(rust-types)* Keep deser on nullable fields ([#2322](https://github.com/gtema/openstack/pull/2322))

## [0.24.0](https://github.com/gtema/openstack/compare/openstack-types-network-v0.23.0...openstack-types-network-v0.24.0) - 2026-12-07

### Added

- Enable network.trunk resource ([#2195](https://github.com/gtema/openstack/pull/2195))
- Codegenerator changes ([#2176](https://github.com/gtema/openstack/pull/2176))

### Fixed

- Trunk subports operations and port trunk_details ([#2199](https://github.com/gtema/openstack/pull/2199))

### Other

- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))
- [**breaking**] Replace chrono with jiff ([#2132](https://github.com/gtema/openstack/pull/2132))

## [0.23.0](https://github.com/gtema/openstack/compare/openstack-types-network-v0.22.8...openstack-types-network-v0.23.0) - 2026-11-12

### Added

- Latest codegenerator content ([#2111](https://github.com/gtema/openstack/pull/2111))
- *(rust)* Roll out --wait to block-storage/manila ([#2001](https://github.com/gtema/openstack/pull/2001))

## [0.22.8](https://github.com/gtema/openstack/compare/openstack-types-network-v0.22.7...openstack-types-network-v0.22.8) - 2026-09-07

### Added

- Source ColumnSpec from config.yaml ([#1915](https://github.com/gtema/openstack/pull/1915))
- *(sdk)* Start populating max_ver and min_ver ([#1881](https://github.com/gtema/openstack/pull/1881))
- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))

### Fixed

- *(openapi)* Param dedupe in neutron ([#1969](https://github.com/gtema/openstack/pull/1969))

## [0.22.7](https://github.com/gtema/openstack/compare/openstack-types-network-v0.1.0...openstack-types-network-v0.22.7) - 2026-06-01

### Other

- *(ci)* Changes necessary for making initial release ([#1768](https://github.com/gtema/openstack/pull/1768))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-types-network-v0.1.0) - 2026-05-14

### Other

- Render types to separate crates ([#1716](https://github.com/gtema/openstack/pull/1716))
- Introduce dedicated types crates ([#1715](https://github.com/gtema/openstack/pull/1715))
