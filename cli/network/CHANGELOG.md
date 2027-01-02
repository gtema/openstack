# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.0](https://github.com/gtema/openstack/compare/openstack-cli-network-v0.15.0...openstack-cli-network-v0.16.0) - 2027-01-02

### Fixed

- *(cli)* Fix json pointer for create --wait ([#2255](https://github.com/gtema/openstack/pull/2255))

### Other

- *(cli)* Add network functional tests ([#2331](https://github.com/gtema/openstack/pull/2331))

## [0.15.0](https://github.com/gtema/openstack/compare/openstack-cli-network-v0.14.0...openstack-cli-network-v0.15.0) - 2026-12-07

### Added

- Wire network.trunk commands in CLI ([#2200](https://github.com/gtema/openstack/pull/2200))
- Enable network.trunk resource ([#2195](https://github.com/gtema/openstack/pull/2195))
- Codegenerator changes ([#2176](https://github.com/gtema/openstack/pull/2176))

### Fixed

- Trunk subports operations and port trunk_details ([#2199](https://github.com/gtema/openstack/pull/2199))
- Delete commands don't expect body ([#2194](https://github.com/gtema/openstack/pull/2194))

### Other

- Apply cargo-clippy to new code ([#2203](https://github.com/gtema/openstack/pull/2203))
- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))

## [0.14.0](https://github.com/gtema/openstack/compare/openstack-cli-network-v0.13.8...openstack-cli-network-v0.14.0) - 2026-11-12

### Added

- Latest codegenerator content ([#2111](https://github.com/gtema/openstack/pull/2111))
- *(rust)* Roll out --wait to some resources ([#1998](https://github.com/gtema/openstack/pull/1998))

### Fixed

- *(rust)* Lowercase header names ([#1991](https://github.com/gtema/openstack/pull/1991))

## [0.13.8](https://github.com/gtema/openstack/compare/openstack-cli-network-v0.13.7...openstack-cli-network-v0.13.8) - 2026-09-07

### Added

- Source ColumnSpec from config.yaml ([#1915](https://github.com/gtema/openstack/pull/1915))
- Dispatch response schema per negotiated microversion ([#1907](https://github.com/gtema/openstack/pull/1907))
- *(sdk)* Start populating max_ver and min_ver ([#1881](https://github.com/gtema/openstack/pull/1881))
- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))
- *(cli)* Add service command version dispatch ([#1848](https://github.com/gtema/openstack/pull/1848))

### Fixed

- *(openapi)* Param dedupe in neutron ([#1969](https://github.com/gtema/openstack/pull/1969))

### Other

- Stop use deprecated RawQuery/RawQueryAsync ([#1889](https://github.com/gtema/openstack/pull/1889))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-cli-network-v0.1.0) - 2026-05-14

### Other

- Combine cli-core and cli-cmd into one folder ([#1761](https://github.com/gtema/openstack/pull/1761))
