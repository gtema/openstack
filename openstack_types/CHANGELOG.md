# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.25.0](https://github.com/gtema/openstack/compare/openstack_types-v0.24.0...openstack_types-v0.25.0) - 2027-01-02

### Added

- *(tui)* Add identity enable/disable requests ([#2305](https://github.com/gtema/openstack/pull/2305))
- Add tokenless auth headers to openapi ([#2286](https://github.com/gtema/openstack/pull/2286))
- *(ironic)* Build sdk and cli ([#2265](https://github.com/gtema/openstack/pull/2265))
- *(watcher)* Generate types, sdk and cli ([#2263](https://github.com/gtema/openstack/pull/2263))
- *(image)* Expand few usage schemas ([#2258](https://github.com/gtema/openstack/pull/2258))
- Bootstrap sdk/cli for 4 new services ([#2241](https://github.com/gtema/openstack/pull/2241))

### Fixed

- Regenerate placement and compute fixes ([#2345](https://github.com/gtema/openstack/pull/2345))
- *(key-manager)* Fix CLI resource bugs ([#2343](https://github.com/gtema/openstack/pull/2343))
- *(openapi)* Add sudo headers to DNS quota set ([#2338](https://github.com/gtema/openstack/pull/2338))
- *(openapi)* Keep DNS list parameters apart ([#2337](https://github.com/gtema/openstack/pull/2337))
- *(openapi)* Relax backup change responses ([#2329](https://github.com/gtema/openstack/pull/2329))
- *(rust-cli)* Output map of list call as object ([#2324](https://github.com/gtema/openstack/pull/2324))
- *(glance)* Info stores required parameters ([#2289](https://github.com/gtema/openstack/pull/2289))
- *(keystone)* Switch links to object instead of array ([#2287](https://github.com/gtema/openstack/pull/2287))
- *(identity)* Auth schemas ([#2285](https://github.com/gtema/openstack/pull/2285))
- *(barbican)* Add parameters to consumers and secret_stores ([#2284](https://github.com/gtema/openstack/pull/2284))
- *(glance)* vendored schemas ([#2276](https://github.com/gtema/openstack/pull/2276))
- *(load-balancer)* Removed empty stub body ([#2257](https://github.com/gtema/openstack/pull/2257))
- *(barbican)* Match canonical path for 2 endpoints ([#2256](https://github.com/gtema/openstack/pull/2256))
- *(cinder)* Vendored schemas ([#2251](https://github.com/gtema/openstack/pull/2251))
- *(placement)* Allocation and inventories responses ([#2249](https://github.com/gtema/openstack/pull/2249))
- *(baremetal)* Regenerate baremetal ([#2244](https://github.com/gtema/openstack/pull/2244))
- *(placement)* Regenerate placement ([#2243](https://github.com/gtema/openstack/pull/2243))

### Other

- Regenerate baremetal ([#2306](https://github.com/gtema/openstack/pull/2306))
- *(keystone)* use Keystone's schema where available ([#2291](https://github.com/gtema/openstack/pull/2291))
- Replace latest openapi spec with symlink ([#2253](https://github.com/gtema/openstack/pull/2253))
- *(image)* Regenerate image ([#2250](https://github.com/gtema/openstack/pull/2250))
- *(placement)* Extract schemas and versions by introspection ([#2247](https://github.com/gtema/openstack/pull/2247))
- Regenerate baremetal ([#2246](https://github.com/gtema/openstack/pull/2246))
- Regenerate compute ([#2245](https://github.com/gtema/openstack/pull/2245))

## [0.24.0](https://github.com/gtema/openstack/compare/openstack_types-v0.23.0...openstack_types-v0.24.0) - 2026-12-07

### Added

- *(placement)* Add Root version path schema ([#2232](https://github.com/gtema/openstack/pull/2232))
- Start generating openstack_types for Ironic ([#2231](https://github.com/gtema/openstack/pull/2231))
- Start building openstack_types for Manila ([#2230](https://github.com/gtema/openstack/pull/2230))
- Bootstrap xx_types crates for new services ([#2228](https://github.com/gtema/openstack/pull/2228))
- Treat image stage and import as image actions ([#2211](https://github.com/gtema/openstack/pull/2211))
- Drop remains of magnum federation ([#2210](https://github.com/gtema/openstack/pull/2210))
- Switch Barbican transport_key to SQLAlchemy model ([#2209](https://github.com/gtema/openstack/pull/2209))
- Enable network.trunk resource ([#2195](https://github.com/gtema/openstack/pull/2195))
- Wire Barbican CLI ([#2193](https://github.com/gtema/openstack/pull/2193))
- Add key-manager sdk/cli/types ([#2192](https://github.com/gtema/openstack/pull/2192))
- Add ResourceRef type support for key-manager ([#2190](https://github.com/gtema/openstack/pull/2190))
- Bootstrap key-manager service integration ([#2180](https://github.com/gtema/openstack/pull/2180))
- Codegenerator changes ([#2176](https://github.com/gtema/openstack/pull/2176))

### Fixed

- Updates from Magnum codegen ([#2229](https://github.com/gtema/openstack/pull/2229))
- Barbican Vendored Schema fixes ([#2204](https://github.com/gtema/openstack/pull/2204))
- Glance image import/stage and vendored tasks schemas ([#2202](https://github.com/gtema/openstack/pull/2202))
- Trunk subports operations and port trunk_details ([#2199](https://github.com/gtema/openstack/pull/2199))
- Fix magnum pecan route extraction ([#2198](https://github.com/gtema/openstack/pull/2198))
- RST conversion and API-ref description merge ([#2196](https://github.com/gtema/openstack/pull/2196))
- Correct nova.volume_attachment schema ([#2177](https://github.com/gtema/openstack/pull/2177))

### Other

- Drop unused SecretCreateRequest body ([#2205](https://github.com/gtema/openstack/pull/2205))
- Add key-manager version discovery route ([#2206](https://github.com/gtema/openstack/pull/2206))
- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))
- [**breaking**] Replace chrono with jiff ([#2132](https://github.com/gtema/openstack/pull/2132))

## [0.23.0](https://github.com/gtema/openstack/compare/openstack_types-v0.22.8...openstack_types-v0.23.0) - 2026-11-12

### Added

- Latest codegenerator content ([#2111](https://github.com/gtema/openstack/pull/2111))
- *(rust)* Roll out --wait to block-storage/manila ([#2001](https://github.com/gtema/openstack/pull/2001))

### Fixed

- Address required-but-nullable ([#2114](https://github.com/gtema/openstack/pull/2114))
- *(rust)* Lowercase header names ([#1991](https://github.com/gtema/openstack/pull/1991))

## [0.22.8](https://github.com/gtema/openstack/compare/openstack_types-v0.22.7...openstack_types-v0.22.8) - 2026-09-07

### Added

- *(rust-tui)* Enable ResourceBehaviour for next services ([#1975](https://github.com/gtema/openstack/pull/1975))
- *(rust)* Emit BODY_SCHEMA const on request structs ([#1935](https://github.com/gtema/openstack/pull/1935))
- Implement "waitable" interface for rust ([#1929](https://github.com/gtema/openstack/pull/1929))
- *(tui)* Remove dynamic_item from generated code ([#1919](https://github.com/gtema/openstack/pull/1919))
- Source ColumnSpec from config.yaml ([#1915](https://github.com/gtema/openstack/pull/1915))
- Dispatch response schema per negotiated microversion ([#1907](https://github.com/gtema/openstack/pull/1907))
- Generate mode/action/app wiring per resource ([#1897](https://github.com/gtema/openstack/pull/1897))
- Stream paginated list responses via iter_async ([#1885](https://github.com/gtema/openstack/pull/1885))
- Start populating max_version for sdk ([#1883](https://github.com/gtema/openstack/pull/1883))
- *(sdk)* Start populating max_ver and min_ver ([#1881](https://github.com/gtema/openstack/pull/1881))
- Changes from adapted codegenerator templates ([#1879](https://github.com/gtema/openstack/pull/1879))
- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))

### Fixed

- *(types)* Render nullable arrays as Option ([#1970](https://github.com/gtema/openstack/pull/1970))
- *(openapi)* Param dedupe in neutron ([#1969](https://github.com/gtema/openstack/pull/1969))
- *(openapi)* Safely handle schemas missing 'type' field ([#1967](https://github.com/gtema/openstack/pull/1967))
- Codegenerator fixes ([#1884](https://github.com/gtema/openstack/pull/1884))

## [0.22.6](https://github.com/gtema/openstack/compare/openstack_types-v0.22.5...openstack_types-v0.22.6) - 2026-05-14

### Added

- BS.host.show is a "list" operation ([#1759](https://github.com/gtema/openstack/pull/1759))
- Respect MV based responses ([#1745](https://github.com/gtema/openstack/pull/1745))
- Start respecting MV response candidates ([#1744](https://github.com/gtema/openstack/pull/1744))
- Sync changes from codegenerator ([#1662](https://github.com/gtema/openstack/pull/1662))
- Update to 2024 rust edition ([#1658](https://github.com/gtema/openstack/pull/1658))

### Fixed

- Discard deviating domain in pagination links ([#1763](https://github.com/gtema/openstack/pull/1763))
- Try deserialization to multiple schemas ([#1746](https://github.com/gtema/openstack/pull/1746))

### Other

- Render types to separate crates ([#1716](https://github.com/gtema/openstack/pull/1716))
- Introduce dedicated types crates ([#1715](https://github.com/gtema/openstack/pull/1715))
- *(sdk)* Make sdk service impls standalone crates ([#1714](https://github.com/gtema/openstack/pull/1714))
- Unvendor nova.server_diagnostics schema ([#1712](https://github.com/gtema/openstack/pull/1712))
- *(deps)* Bump uuid from 1.22.0 to 1.23.0 ([#1702](https://github.com/gtema/openstack/pull/1702))
- Repair codegenerator ([#1701](https://github.com/gtema/openstack/pull/1701))
- *(deps)* Bump uuid from 1.21.0 to 1.22.0 ([#1674](https://github.com/gtema/openstack/pull/1674))
- *(deps)* Bump uuid from 1.20.0 to 1.21.0 ([#1648](https://github.com/gtema/openstack/pull/1648))
- *(deps)* Bump uuid from 1.19.0 to 1.20.0 ([#1627](https://github.com/gtema/openstack/pull/1627))
- Add trailing punctuation ([#1623](https://github.com/gtema/openstack/pull/1623))

## [0.22.4](https://github.com/gtema/openstack/compare/openstack_types-v0.22.3...openstack_types-v0.22.4) - 2026-01-16

### Added

- Normalize bs.scheduler-stat naming ([#1585](https://github.com/gtema/openstack/pull/1585))
- New generated content ([#1575](https://github.com/gtema/openstack/pull/1575))

### Fixed

- Fix neutron qos/policies.rules definition ([#1579](https://github.com/gtema/openstack/pull/1579))
- Adapt to the keystone-ng changes ([#1567](https://github.com/gtema/openstack/pull/1567))
- User expiring membership for federated users ([#425](https://github.com/gtema/openstack/pull/425)) ([#1554](https://github.com/gtema/openstack/pull/1554))

### Other

- Try to improve handling for '{}' schemas ([#1607](https://github.com/gtema/openstack/pull/1607))
- Switch more integration tests to use API ([#487](https://github.com/gtema/openstack/pull/487)) ([#1598](https://github.com/gtema/openstack/pull/1598))
- Prepare update of the block-storage data ([#1572](https://github.com/gtema/openstack/pull/1572))
- *(deps)* Bump uuid from 1.18.1 to 1.19.0 ([#1551](https://github.com/gtema/openstack/pull/1551))

## [0.22.3](https://github.com/gtema/openstack/compare/openstack_types-v0.22.2...openstack_types-v0.22.3) - 2025-11-19

### Added

- No `unwrap` and `expect` in generated code ([#1511](https://github.com/gtema/openstack/pull/1511))

### Other

- Update keystone-ng doc links ([#1519](https://github.com/gtema/openstack/pull/1519))
- Periodic content sync ([#1501](https://github.com/gtema/openstack/pull/1501))

## [0.22.2](https://github.com/gtema/openstack/compare/openstack_types-v0.22.1...openstack_types-v0.22.2) - 2025-10-14

### Added

- Prepare generation of create types for tui ([#1468](https://github.com/gtema/openstack/pull/1468))
- Add support for token restrictions ([#1458](https://github.com/gtema/openstack/pull/1458))
- Add keystone_ng idp and mapping ([#1427](https://github.com/gtema/openstack/pull/1427))
- Implement passkey registration and auth ([#1418](https://github.com/gtema/openstack/pull/1418))
- Add port parameter to the loadbalancer resource ([#1417](https://github.com/gtema/openstack/pull/1417))
- Default to u32 when maximum is unset ([#1416](https://github.com/gtema/openstack/pull/1416))
- Start generating keystone-ng code ([#1415](https://github.com/gtema/openstack/pull/1415))
- Improve openapi type conversion ([#1412](https://github.com/gtema/openstack/pull/1412))

### Fixed

- Patch the neutron.network.l2_adjacency type ([#1476](https://github.com/gtema/openstack/pull/1476))
- Fix i32/u32 types in few object-store operations ([#1413](https://github.com/gtema/openstack/pull/1413))

### Other

- Fix newly identified typos ([#1455](https://github.com/gtema/openstack/pull/1455))
- Add keystone-ng idp and mapping resources metadata ([#1433](https://github.com/gtema/openstack/pull/1433))

## [0.22.1](https://github.com/gtema/openstack/compare/openstack_types-v0.22.0...openstack_types-v0.22.1) - 2025-09-07

### Added

- Workaround BS quota api path issues ([#1404](https://github.com/gtema/openstack/pull/1404))
- Add response key hack to the BS quota resources ([#1397](https://github.com/gtema/openstack/pull/1397))

### Other

- *(deps)* Bump uuid from 1.17.0 to 1.18.0 ([#1372](https://github.com/gtema/openstack/pull/1372))
- Address new linter warning (MISMATCHED_LIFETIME_SYNTAXES) ([#1371](https://github.com/gtema/openstack/pull/1371))

## [0.22.0](https://github.com/gtema/openstack/compare/openstack_types-v0.21.4...openstack_types-v0.22.0) - 2025-07-28

### Added

- Fix octavia operations with empty response body ([#1358](https://github.com/gtema/openstack/pull/1358))
- Set header parameters in the cli ([#1357](https://github.com/gtema/openstack/pull/1357))
- Add header query params to dns list operations ([#1349](https://github.com/gtema/openstack/pull/1349))
- OpenAPI: Fix arrays without `items` ([#1348](https://github.com/gtema/openstack/pull/1348))

### Other

- Add more deserialization tests ([#1359](https://github.com/gtema/openstack/pull/1359))
- [**breaking**] Change signature for adding request headers ([#1356](https://github.com/gtema/openstack/pull/1356))

## [0.21.4](https://github.com/gtema/openstack/compare/openstack_types-v0.21.3...openstack_types-v0.21.4) - 2025-07-11

### Added

- Make image.locations.metadata not required ([#1318](https://github.com/gtema/openstack/pull/1318))
- Improve UX clarity of "limit" query parameter ([#1313](https://github.com/gtema/openstack/pull/1313))
- OpenAPI: Fix nova examples ([#1312](https://github.com/gtema/openstack/pull/1312))
- Ensure schemas are not duplicated ([#1311](https://github.com/gtema/openstack/pull/1311))

### Other

- Init mock test for other services ([#1253](https://github.com/gtema/openstack/pull/1253))

## [0.21.3](https://github.com/gtema/openstack/compare/openstack_types-v0.21.2...openstack_types-v0.21.3) - 2025-06-07

### Added

- Use operation_type when operation_name is empty ([#1284](https://github.com/gtema/openstack/pull/1284))

## [0.21.2](https://github.com/gtema/openstack/compare/openstack_types-v0.21.1...openstack_types-v0.21.2) - 2025-05-28

### Added

- Make openapi specs reproducible ([#1244](https://github.com/gtema/openstack/pull/1244))

### Fixed

- Fix dns qp marker parameter name ([#1268](https://github.com/gtema/openstack/pull/1268))
- Fix type conversion of const bool ([#1258](https://github.com/gtema/openstack/pull/1258))
- Ensure swift bytes are positive integers ([#1255](https://github.com/gtema/openstack/pull/1255))
- Add missed serde macros in types ([#1254](https://github.com/gtema/openstack/pull/1254))

### Other

- Add global clippy config ([#1252](https://github.com/gtema/openstack/pull/1252))
- Fix lint for openstack_types tests ([#1250](https://github.com/gtema/openstack/pull/1250))

## [0.21.1](https://github.com/gtema/openstack/compare/openstack_types-v0.21.0...openstack_types-v0.21.1) - 2025-05-18

### Added

- Hopefully address nested structures renaming race ([#1237](https://github.com/gtema/openstack/pull/1237))
- Add cascade QP for delete octavia loadbalancer ([#1204](https://github.com/gtema/openstack/pull/1204))
- Include openapi spec into the openstack_types ([#1200](https://github.com/gtema/openstack/pull/1200))

### Fixed

- Address explicit nullable types in network ([#1226](https://github.com/gtema/openstack/pull/1226))
- Adjust fip.port_details schema ([#1211](https://github.com/gtema/openstack/pull/1211))
- Fix server schema ([#1210](https://github.com/gtema/openstack/pull/1210))
- Fix fip.port_details schema ([#1209](https://github.com/gtema/openstack/pull/1209))

### Other

- Fix typos in parameter names ([#1203](https://github.com/gtema/openstack/pull/1203))
- Initialize mock testing ([#1202](https://github.com/gtema/openstack/pull/1202))

## [0.21.0](https://github.com/gtema/openstack/compare/openstack_types-v0.20.1...openstack_types-v0.21.0) - 2025-05-05

### Added

- Add instance_uuid to the instance action schema ([#1160](https://github.com/gtema/openstack/pull/1160))
- Fix BS response schemas ([#1159](https://github.com/gtema/openstack/pull/1159))
- Switch cli to openstack_types ([#1158](https://github.com/gtema/openstack/pull/1158))
- Switch tui and cli to openstack_types ([#1148](https://github.com/gtema/openstack/pull/1148))
- Adapt openstack_types to structable_derive 0.2 ([#1147](https://github.com/gtema/openstack/pull/1147))
- Use dedicated deser helpers in response types ([#1142](https://github.com/gtema/openstack/pull/1142))
- Allow serialization of the Enum based status ([#1141](https://github.com/gtema/openstack/pull/1141))
- Sort types enum kinds alphabetically ([#1140](https://github.com/gtema/openstack/pull/1140))
- Make StructTable serialize the property ([#1135](https://github.com/gtema/openstack/pull/1135))

### Fixed

- Fix few nova response schemas ([#1175](https://github.com/gtema/openstack/pull/1175))
- Fix security-group.rule.port_range_xx type ([#1171](https://github.com/gtema/openstack/pull/1171))
- Add new deser_num_str and deser_bool_str ([#1136](https://github.com/gtema/openstack/pull/1136))

### Other

- Separate structable into separate repository ([#1145](https://github.com/gtema/openstack/pull/1145))
- Fix linter for openstack_types again ([#1139](https://github.com/gtema/openstack/pull/1139))
- Fix linter complains introduced in last commit ([#1138](https://github.com/gtema/openstack/pull/1138))
- Add deser for Option<xxx> ([#1137](https://github.com/gtema/openstack/pull/1137))
