# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.25.0](https://github.com/gtema/openstack/compare/openstack-types-compute-v0.24.0...openstack-types-compute-v0.25.0) - 2027-01-02

### Fixed

- Regenerate placement and compute fixes ([#2345](https://github.com/gtema/openstack/pull/2345))
- *(compute)* Unwrap interface list response ([#2323](https://github.com/gtema/openstack/pull/2323))
- *(rust-types)* Keep deser on nullable fields ([#2322](https://github.com/gtema/openstack/pull/2322))

## [0.24.0](https://github.com/gtema/openstack/compare/openstack-types-compute-v0.23.0...openstack-types-compute-v0.24.0) - 2026-12-07

### Fixed

- Tui quotas missed project_name ([#2189](https://github.com/gtema/openstack/pull/2189))
- Correct nova.volume_attachment schema ([#2177](https://github.com/gtema/openstack/pull/2177))

### Other

- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))
- [**breaking**] Replace chrono with jiff ([#2132](https://github.com/gtema/openstack/pull/2132))

## [0.23.0](https://github.com/gtema/openstack/compare/openstack-types-compute-v0.22.8...openstack-types-compute-v0.23.0) - 2026-11-12

### Added

- Latest codegenerator content ([#2111](https://github.com/gtema/openstack/pull/2111))

## [0.22.8](https://github.com/gtema/openstack/compare/openstack-types-compute-v0.22.7...openstack-types-compute-v0.22.8) - 2026-09-07

### Added

- *(rust)* Emit BODY_SCHEMA const on request structs ([#1935](https://github.com/gtema/openstack/pull/1935))
- Implement "waitable" interface for rust ([#1929](https://github.com/gtema/openstack/pull/1929))
- *(tui)* Remove dynamic_item from generated code ([#1919](https://github.com/gtema/openstack/pull/1919))
- Source ColumnSpec from config.yaml ([#1915](https://github.com/gtema/openstack/pull/1915))
- Dispatch response schema per negotiated microversion ([#1907](https://github.com/gtema/openstack/pull/1907))
- Generate mode/action/app wiring per resource ([#1897](https://github.com/gtema/openstack/pull/1897))
- Start populating max_version for sdk ([#1883](https://github.com/gtema/openstack/pull/1883))
- *(sdk)* Start populating max_ver and min_ver ([#1881](https://github.com/gtema/openstack/pull/1881))
- Changes from adapted codegenerator templates ([#1879](https://github.com/gtema/openstack/pull/1879))
- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))

### Fixed

- *(types)* Render nullable arrays as Option ([#1970](https://github.com/gtema/openstack/pull/1970))
- *(openapi)* Safely handle schemas missing 'type' field ([#1967](https://github.com/gtema/openstack/pull/1967))
- Codegenerator fixes ([#1884](https://github.com/gtema/openstack/pull/1884))

### Other

- Propagate ConfirmableRequest through enums ([#1943](https://github.com/gtema/openstack/pull/1943))

## [0.22.7](https://github.com/gtema/openstack/compare/openstack-types-compute-v0.1.0...openstack-types-compute-v0.22.7) - 2026-06-01

### Other

- *(ci)* Changes necessary for making initial release ([#1768](https://github.com/gtema/openstack/pull/1768))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack-types-compute-v0.1.0) - 2026-05-14

### Added

- BS.host.show is a "list" operation ([#1759](https://github.com/gtema/openstack/pull/1759))
- Start respecting MV response candidates ([#1744](https://github.com/gtema/openstack/pull/1744))

### Other

- Render types to separate crates ([#1716](https://github.com/gtema/openstack/pull/1716))
- Introduce dedicated types crates ([#1715](https://github.com/gtema/openstack/pull/1715))
