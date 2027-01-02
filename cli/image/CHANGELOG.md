# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.0](https://github.com/gtema/openstack/compare/openstack-cli-image-v0.15.0...openstack-cli-image-v0.16.0) - 2027-01-02

### Fixed

- Regenerate list command titles ([#2348](https://github.com/gtema/openstack/pull/2348))
- *(rust-cli)* Allow nulling flat body fields ([#2339](https://github.com/gtema/openstack/pull/2339))
- *(glance)* vendored schemas ([#2276](https://github.com/gtema/openstack/pull/2276))
- *(cli)* Fix json pointer for create --wait ([#2255](https://github.com/gtema/openstack/pull/2255))

### Other

- *(cli)* Add image functional tests ([#2333](https://github.com/gtema/openstack/pull/2333))
- *(image)* Regenerate image ([#2250](https://github.com/gtema/openstack/pull/2250))
- Move download name handling into core ([#2236](https://github.com/gtema/openstack/pull/2236))

## [0.15.0](https://github.com/gtema/openstack/compare/openstack-cli-image-v0.14.0...openstack-cli-image-v0.15.0) - 2026-12-07

### Added

- Treat image stage and import as image actions ([#2211](https://github.com/gtema/openstack/pull/2211))

### Fixed

- Sanitize server-supplied image file name ([#2234](https://github.com/gtema/openstack/pull/2234))
- Glance image import/stage and vendored tasks schemas ([#2202](https://github.com/gtema/openstack/pull/2202))
- Delete commands don't expect body ([#2194](https://github.com/gtema/openstack/pull/2194))

### Other

- Drop wrong image import/stage command ([#2207](https://github.com/gtema/openstack/pull/2207))
- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))

## [0.14.0](https://github.com/gtema/openstack/compare/openstack-cli-image-v0.13.8...openstack-cli-image-v0.14.0) - 2026-11-12

### Added

- *(rust)* Roll out --wait to some resources ([#1998](https://github.com/gtema/openstack/pull/1998))
- Extend 'osc auth' commands ([#1990](https://github.com/gtema/openstack/pull/1990))

## [0.13.8](https://github.com/gtema/openstack/compare/openstack-cli-image-v0.13.7...openstack-cli-image-v0.13.8) - 2026-09-07

### Added

- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))
- *(cli)* Add service command version dispatch ([#1848](https://github.com/gtema/openstack/pull/1848))

### Other

- Stop use deprecated RawQuery/RawQueryAsync ([#1889](https://github.com/gtema/openstack/pull/1889))
- Replace RawQueryAsync trait with combinators ([#1864](https://github.com/gtema/openstack/pull/1864))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-cli-image-v0.1.0) - 2026-05-14

### Other

- Combine cli-core and cli-cmd into one folder ([#1761](https://github.com/gtema/openstack/pull/1761))
