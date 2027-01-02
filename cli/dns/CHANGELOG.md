# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.0](https://github.com/gtema/openstack/compare/openstack-cli-dns-v0.15.0...openstack-cli-dns-v0.16.0) - 2027-01-02

### Fixed

- *(rust-cli)* Allow nulling flat body fields ([#2339](https://github.com/gtema/openstack/pull/2339))
- *(openapi)* Add sudo headers to DNS quota set ([#2338](https://github.com/gtema/openstack/pull/2338))
- *(openapi)* Keep DNS list parameters apart ([#2337](https://github.com/gtema/openstack/pull/2337))
- *(cli)* Fix json pointer for create --wait ([#2255](https://github.com/gtema/openstack/pull/2255))

## [0.15.0](https://github.com/gtema/openstack/compare/openstack-cli-dns-v0.14.0...openstack-cli-dns-v0.15.0) - 2026-12-07

### Fixed

- Delete commands don't expect body ([#2194](https://github.com/gtema/openstack/pull/2194))

### Other

- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))

## [0.14.0](https://github.com/gtema/openstack/compare/openstack-cli-dns-v0.13.8...openstack-cli-dns-v0.14.0) - 2026-11-12

### Added

- Latest codegenerator content ([#2111](https://github.com/gtema/openstack/pull/2111))
- *(rust)* Roll out --wait to some resources ([#1998](https://github.com/gtema/openstack/pull/1998))

## [0.13.8](https://github.com/gtema/openstack/compare/openstack-cli-dns-v0.13.7...openstack-cli-dns-v0.13.8) - 2026-09-07

### Added

- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))
- *(cli)* Add service command version dispatch ([#1848](https://github.com/gtema/openstack/pull/1848))

### Other

- Stop use deprecated RawQuery/RawQueryAsync ([#1889](https://github.com/gtema/openstack/pull/1889))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-cli-dns-v0.1.0) - 2026-05-14

### Other

- Combine cli-core and cli-cmd into one folder ([#1761](https://github.com/gtema/openstack/pull/1761))
