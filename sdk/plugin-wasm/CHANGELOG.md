# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.1](https://github.com/gtema/openstack/compare/openstack-sdk-plugin-wasm-v0.2.0...openstack-sdk-plugin-wasm-v0.2.1) - 2026-12-26

### Fixed

- *(wasm)* Pin P-256 leaf key in tests ([#2302](https://github.com/gtema/openstack/pull/2302))

## [0.2.0](https://github.com/gtema/openstack/compare/openstack-sdk-plugin-wasm-v0.1.1...openstack-sdk-plugin-wasm-v0.2.0) - 2026-12-07

### Fixed

- *(plugin-wasm)* Decode raw Fulcio extensions ([#2129](https://github.com/gtema/openstack/pull/2129))

### Other

- *(wasm)* Generate test fixtures on demand ([#2174](https://github.com/gtema/openstack/pull/2174))
- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))
- [**breaking**] Replace chrono with jiff ([#2132](https://github.com/gtema/openstack/pull/2132))

## [0.1.1](https://github.com/gtema/openstack/compare/openstack-sdk-plugin-wasm-v0.1.0...openstack-sdk-plugin-wasm-v0.1.1) - 2026-11-12

### Fixed

- *(auth)* Unblock external auth plugins ([#2015](https://github.com/gtema/openstack/pull/2015))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-sdk-plugin-wasm-v0.1.0) - 2026-09-07

### Added

- *(wasm)* Expand the plugin I/F ([#1941](https://github.com/gtema/openstack/pull/1941))
- *(wasm)* Complete WASM auth plugins support ([#1938](https://github.com/gtema/openstack/pull/1938))
- *(plugin)* Add versioned plugin storage and lockfile ([#1937](https://github.com/gtema/openstack/pull/1937))
- *(sdk)* Add WASM auth plugin runtime and CLI management ([#1934](https://github.com/gtema/openstack/pull/1934))

### Fixed

- *(deps)* update rust crate base64 to 0.23 ([#1949](https://github.com/gtema/openstack/pull/1949))

### Other

- *(wasm)* Cover registry::update's outcome matrix ([#1974](https://github.com/gtema/openstack/pull/1974))
- Bump jsonschema, rcgen, uuid, owo-colors, syn ([#1964](https://github.com/gtema/openstack/pull/1964))
