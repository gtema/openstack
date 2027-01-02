# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.0](https://github.com/gtema/openstack/compare/openstack-cli-core-v0.15.0...openstack-cli-core-v0.16.0) - 2027-01-02

### Fixed

- *(cli)* Output secret payload and run tests ([#2310](https://github.com/gtema/openstack/pull/2310))

### Other

- *(dns)* Add more cli functests for DNS ([#2341](https://github.com/gtema/openstack/pull/2341))
- Move download name handling into core ([#2236](https://github.com/gtema/openstack/pull/2236))

## [0.15.0](https://github.com/gtema/openstack/compare/openstack-cli-core-v0.14.0...openstack-cli-core-v0.15.0) - 2026-12-07

### Added

- *(config)* Add contexts.yaml support ([#2135](https://github.com/gtema/openstack/pull/2135))

### Fixed

- Sanitize server-supplied image file name ([#2234](https://github.com/gtema/openstack/pull/2234))

### Other

- [**breaking**] Drop RawQuery traits ([#2161](https://github.com/gtema/openstack/pull/2161))
- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))

## [0.14.0](https://github.com/gtema/openstack/compare/openstack-cli-core-v0.13.8...openstack-cli-core-v0.14.0) - 2026-11-12

### Added

- *(config)* Add osc config command scaffolding ([#2007](https://github.com/gtema/openstack/pull/2007))

### Fixed

- *(cli)* Respect enable_hints config option ([#2006](https://github.com/gtema/openstack/pull/2006))

## [0.13.8](https://github.com/gtema/openstack/compare/openstack-cli-core-v0.13.7...openstack-cli-core-v0.13.8) - 2026-09-07

### Added

- Add json_pointer_fallback to server list ([#1968](https://github.com/gtema/openstack/pull/1968))
- *(cli)* Add --os-microversion-strategy flag ([#1946](https://github.com/gtema/openstack/pull/1946))
- *(cli,sdk)* Diverse UX improvements ([#1861](https://github.com/gtema/openstack/pull/1861))
- *(cli)* Add service command version dispatch ([#1848](https://github.com/gtema/openstack/pull/1848))

### Fixed

- CLI error hints for wait combinator failures ([#1971](https://github.com/gtema/openstack/pull/1971))

### Other

- Bump jsonschema, rcgen, uuid, owo-colors, syn ([#1964](https://github.com/gtema/openstack/pull/1964))
- *(deps)* Upgrade comfy-table to version 8 ([#1927](https://github.com/gtema/openstack/pull/1927))

## [0.13.7](https://github.com/gtema/openstack/compare/openstack-cli-core-v0.13.6...openstack-cli-core-v0.13.7) - 2026-06-01

### Other

- *(ci)* Changes necessary for making initial release ([#1768](https://github.com/gtema/openstack/pull/1768))

## [0.13.5](https://github.com/gtema/openstack/releases/tag/openstack-cli-core-v0.13.5) - 2026-05-14

### Other

- Combine cli-core and cli-cmd into one folder ([#1761](https://github.com/gtema/openstack/pull/1761))
