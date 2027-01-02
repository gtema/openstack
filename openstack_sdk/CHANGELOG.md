# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.25.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.24.0...openstack_sdk-v0.25.0) - 2027-01-02

### Added

- Bootstrap sdk/cli for 4 new services ([#2241](https://github.com/gtema/openstack/pull/2241))

### Fixed

- *(cli)* Output secret payload and run tests ([#2310](https://github.com/gtema/openstack/pull/2310))
- *(sdk)* Select endpoint by major version ([#2309](https://github.com/gtema/openstack/pull/2309))
- *(sdk)* Keep version discovery on re-auth ([#2340](https://github.com/gtema/openstack/pull/2340))

### Other

- *(deps)* Mass update of dependencies ([#2359](https://github.com/gtema/openstack/pull/2359))

## [0.24.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.23.0...openstack_sdk-v0.24.0) - 2026-12-07

### Added

- Clean up network trunks ([#2201](https://github.com/gtema/openstack/pull/2201))
- Bootstrap key-manager service integration ([#2180](https://github.com/gtema/openstack/pull/2180))
- *(config)* Add version to contexts.yaml ([#2175](https://github.com/gtema/openstack/pull/2175))
- *(config)* Add contexts.yaml support ([#2135](https://github.com/gtema/openstack/pull/2135))

### Fixed

- *(sdk)* Load cacert as PEM or DER, fail loudly ([#2163](https://github.com/gtema/openstack/pull/2163))

### Other

- [**breaking**] Drop RawQuery traits ([#2161](https://github.com/gtema/openstack/pull/2161))
- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))
- [**breaking**] Replace chrono with jiff ([#2132](https://github.com/gtema/openstack/pull/2132))

## [0.23.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.22.8...openstack_sdk-v0.23.0) - 2026-11-12

### Added

- *(sdk)* Split CloudConfig to public and secure ([#2021](https://github.com/gtema/openstack/pull/2021))
- *(sdk)* Add more project cleanup resources ([#2003](https://github.com/gtema/openstack/pull/2003))
- *(sdk)* Extend project-cleanup providers ([#2000](https://github.com/gtema/openstack/pull/2000))
- Extend cleanup providers + functional test ([#1999](https://github.com/gtema/openstack/pull/1999))
- *(sdk)* Add project-cleanup subsystem core engine ([#1996](https://github.com/gtema/openstack/pull/1996))
- Extend 'osc auth' commands ([#1990](https://github.com/gtema/openstack/pull/1990))
- *(sdk)* Make CloudConfig serializable ([#2031](https://github.com/gtema/openstack/pull/2031))

### Fixed

- *(sdk)* Log full resource on cleanup failure ([#2023](https://github.com/gtema/openstack/pull/2023))
- *(auth)* Unblock external auth plugins ([#2015](https://github.com/gtema/openstack/pull/2015))
- *(deps)* update rust crate petgraph to 0.8 ([#2009](https://github.com/gtema/openstack/pull/2009))

### Other

- *(deps)* Bump parking_lot from 0.12.5 to 0.13.0 ([#2057](https://github.com/gtema/openstack/pull/2057))
- *(sdk)* Disable on-disk auth cache in mock tests ([#1985](https://github.com/gtema/openstack/pull/1985))
- *(sdk)* Drop deprecated calls and dead code ([#2016](https://github.com/gtema/openstack/pull/2016))

## [0.22.8](https://github.com/gtema/openstack/compare/openstack_sdk-v0.22.7...openstack_sdk-v0.22.8) - 2026-09-07

### Added

- *(sdk)* Add WASM auth plugin runtime and CLI management ([#1934](https://github.com/gtema/openstack/pull/1934))
- Add microversion negotiation strategy to RestClient ([#1918](https://github.com/gtema/openstack/pull/1918))
- Add fuzz more targets ([#1905](https://github.com/gtema/openstack/pull/1905))
- *(sdk)* Add builder for AsyncOpenStack/OpenStack ([#1899](https://github.com/gtema/openstack/pull/1899))
- *(sdk)* Start populating max_ver and min_ver ([#1881](https://github.com/gtema/openstack/pull/1881))
- *(cli,sdk)* Diverse UX improvements ([#1861](https://github.com/gtema/openstack/pull/1861))
- *(sdk)* Add background token auto-renewal ([#1859](https://github.com/gtema/openstack/pull/1859))
- Add region switching support ([#1820](https://github.com/gtema/openstack/pull/1820))
- Enable catalog refresh ([#1800](https://github.com/gtema/openstack/pull/1800))
- Add OIDC client credentials authentication plugin ([#1798](https://github.com/gtema/openstack/pull/1798))
- Introduce possibility to skip auth cache ([#1791](https://github.com/gtema/openstack/pull/1791))
- *(tui)* Further work for editor ([#1936](https://github.com/gtema/openstack/pull/1936))
- Further preparation for the '--wait' support ([#1923](https://github.com/gtema/openstack/pull/1923))
- Add Wait combinator for polling resources ([#1906](https://github.com/gtema/openstack/pull/1906))
- Surface negotiated microversion end to end ([#1902](https://github.com/gtema/openstack/pull/1902))
- *(state)* Add file locking to auth cache ([#1793](https://github.com/gtema/openstack/pull/1793))

### Fixed

- *(sdk)* Harden auth cache key, validity, and GC ([#1860](https://github.com/gtema/openstack/pull/1860))
- *(sdk)* Replace RwLock poisoning with parking_lot ([#1858](https://github.com/gtema/openstack/pull/1858))
- *(sdk)* Call anchor_plugins() unconditionally in new_impl ([#1856](https://github.com/gtema/openstack/pull/1856))
- *(sdk)* Single-flight re-authentication on 401 ([#1849](https://github.com/gtema/openstack/pull/1849))
- *(sdk)* Preserve request headers on 401 retry ([#1834](https://github.com/gtema/openstack/pull/1834))
- Use weak deps for async/sync feature propagation ([#1812](https://github.com/gtema/openstack/pull/1812))
- *(auth-core)* Improve auth-core quality ([#1794](https://github.com/gtema/openstack/pull/1794))
- *(sdk)* Make response-schema dispatch honor mv_strategy ([#1942](https://github.com/gtema/openstack/pull/1942))
- Use current MV when max is not set ([#1920](https://github.com/gtema/openstack/pull/1920))
- *(sdk)* Fix microversion header negotiation ([#1863](https://github.com/gtema/openstack/pull/1863))
- Fix sha2 0.11 LowerHex removal in config hash ([#1878](https://github.com/gtema/openstack/pull/1878))

### Other

- *(sdk)* Decompose authorize_with_auth_helper ([#1972](https://github.com/gtema/openstack/pull/1972))
- Replace RawQueryAsync trait with combinators ([#1864](https://github.com/gtema/openstack/pull/1864))
- Apply clippy 1.97 ([#1847](https://github.com/gtema/openstack/pull/1847))
- Unify sync client as thin facade over async ([#1835](https://github.com/gtema/openstack/pull/1835))
- Improve auth plugins ([#1796](https://github.com/gtema/openstack/pull/1796))
- Consolidate auth/catalog/state into SessionContext ([#1789](https://github.com/gtema/openstack/pull/1789))
- Propagate ConfirmableRequest through enums ([#1943](https://github.com/gtema/openstack/pull/1943))
- *(sdk)* Move Dialoguer AuthHelper to auth-core ([#1865](https://github.com/gtema/openstack/pull/1865))
- Bump dependencies ([#1857](https://github.com/gtema/openstack/pull/1857))

## [0.22.7](https://github.com/gtema/openstack/compare/openstack_sdk-v0.22.6...openstack_sdk-v0.22.7) - 2026-06-01

### Added

- Start building documentation for clouds.yaml ([#1780](https://github.com/gtema/openstack/pull/1780))

### Other

- *(ci)* Changes necessary for making initial release ([#1768](https://github.com/gtema/openstack/pull/1768))

## [0.22.6](https://github.com/gtema/openstack/compare/openstack_sdk-v0.22.5...openstack_sdk-v0.22.6) - 2026-05-14

### Added

- Split out remaining auth methods to plugins ([#1680](https://github.com/gtema/openstack/pull/1680))
- Sync changes from codegenerator ([#1662](https://github.com/gtema/openstack/pull/1662))
- Update to 2024 rust edition ([#1658](https://github.com/gtema/openstack/pull/1658))
- Split openstack_sdk crate ([#1655](https://github.com/gtema/openstack/pull/1655))
- Start respecting MV response candidates ([#1744](https://github.com/gtema/openstack/pull/1744))

### Fixed

- Add endpoint interface handling ([#1728](https://github.com/gtema/openstack/pull/1728))
- Discard deviating domain in pagination links ([#1763](https://github.com/gtema/openstack/pull/1763))
- Respect `response_list_item_key` outside of pagination ([#1753](https://github.com/gtema/openstack/pull/1753))

### Other

- Combine cli-core and cli-cmd into one folder ([#1761](https://github.com/gtema/openstack/pull/1761))
- Introduce dedicated types crates ([#1715](https://github.com/gtema/openstack/pull/1715))
- Split sdk crate into subcrates ([#1713](https://github.com/gtema/openstack/pull/1713))
- Update sdk service impl to use core crate ([#1711](https://github.com/gtema/openstack/pull/1711))
- Remove unused features ([#1710](https://github.com/gtema/openstack/pull/1710))
- Repair codegenerator ([#1701](https://github.com/gtema/openstack/pull/1701))
- Move client back to `openstack_sdk` ([#1670](https://github.com/gtema/openstack/pull/1670))
- Trait-ize auth plugins ([#1668](https://github.com/gtema/openstack/pull/1668))
- Add trailing punctuation ([#1623](https://github.com/gtema/openstack/pull/1623))
- Changes from Keystone webauthn api tests ([#1615](https://github.com/gtema/openstack/pull/1615))

## [0.22.5](https://github.com/gtema/openstack/compare/openstack_sdk-v0.22.4...openstack_sdk-v0.22.5) - 2026-01-17

### Fixed

- Ensure OS is considered for auth cache file ([#1613](https://github.com/gtema/openstack/pull/1613))

### Other

- Fix passkey resource api version ([#1611](https://github.com/gtema/openstack/pull/1611))

## [0.22.4](https://github.com/gtema/openstack/compare/openstack_sdk-v0.22.3...openstack_sdk-v0.22.4) - 2026-01-16

### Added

- Normalize bs.scheduler-stat naming ([#1585](https://github.com/gtema/openstack/pull/1585))
- Add pagination to the attribute mappings ([#467](https://github.com/gtema/openstack/pull/467)) ([#1577](https://github.com/gtema/openstack/pull/1577))
- New generated content ([#1575](https://github.com/gtema/openstack/pull/1575))
- Add identity.idp pagination ([#1563](https://github.com/gtema/openstack/pull/1563))

### Fixed

- Adapt to the keystone-ng changes ([#1567](https://github.com/gtema/openstack/pull/1567))
- User expiring membership for federated users ([#425](https://github.com/gtema/openstack/pull/425)) ([#1554](https://github.com/gtema/openstack/pull/1554))

### Other

- Replace abandoned `bincode` with `postcard` ([#1608](https://github.com/gtema/openstack/pull/1608))
- Try to improve handling for '{}' schemas ([#1607](https://github.com/gtema/openstack/pull/1607))
- Mass update of dependencies ([#1601](https://github.com/gtema/openstack/pull/1601))
- Prepare update of the block-storage data ([#1572](https://github.com/gtema/openstack/pull/1572))

## [0.22.3](https://github.com/gtema/openstack/compare/openstack_sdk-v0.22.2...openstack_sdk-v0.22.3) - 2025-11-19

### Added

- Complete removing `unwrap` and `expect` use ([#1516](https://github.com/gtema/openstack/pull/1516))
- No `unwrap` and `expect` in generated code ([#1511](https://github.com/gtema/openstack/pull/1511))
- Clean use of `uwrap` and `expect` in `openstack_sdk` ([#1509](https://github.com/gtema/openstack/pull/1509))
- Replace unwrap in `api_version` and `xtask` ([#1507](https://github.com/gtema/openstack/pull/1507))
- Make `Findable` trait using `Result` consistently ([#1506](https://github.com/gtema/openstack/pull/1506))
- Cleanup some potential panics in pagination ([#1504](https://github.com/gtema/openstack/pull/1504))

### Fixed

- Do not stop version discovery on unreachable url ([#1495](https://github.com/gtema/openstack/pull/1495))

### Other

- Update keystone-ng doc links ([#1519](https://github.com/gtema/openstack/pull/1519))
- *(deps)* Bump hyper from 1.7.0 to 1.8.1 ([#1518](https://github.com/gtema/openstack/pull/1518))
- Periodic content sync ([#1501](https://github.com/gtema/openstack/pull/1501))

## [0.22.2](https://github.com/gtema/openstack/compare/openstack_sdk-v0.22.1...openstack_sdk-v0.22.2) - 2025-10-14

### Added

- Add create security group rule support ([#1470](https://github.com/gtema/openstack/pull/1470))
- Prepare generation of create types for tui ([#1468](https://github.com/gtema/openstack/pull/1468))
- Add socks feature to reqwest ([#1460](https://github.com/gtema/openstack/pull/1460))
- Add connection pooling in openstack_sdk ([#1459](https://github.com/gtema/openstack/pull/1459))
- Add support for token restrictions ([#1458](https://github.com/gtema/openstack/pull/1458))
- Implement JWT login ([#1443](https://github.com/gtema/openstack/pull/1443))
- Add keystone_ng idp and mapping ([#1427](https://github.com/gtema/openstack/pull/1427))
- Implement passkey registration and auth ([#1418](https://github.com/gtema/openstack/pull/1418))
- Enable `OS_CLIENT_CONFIG_PATH` environment variable ([#1419](https://github.com/gtema/openstack/pull/1419))
- Add port parameter to the loadbalancer resource ([#1417](https://github.com/gtema/openstack/pull/1417))
- Start generating keystone-ng code ([#1415](https://github.com/gtema/openstack/pull/1415))
- Improve openapi type conversion ([#1412](https://github.com/gtema/openstack/pull/1412))

### Fixed

- Fix the federation auth url for v4 ([#1438](https://github.com/gtema/openstack/pull/1438))
- Expand `~` in the OS_CLIENT_CONFIG_PATH ([#1435](https://github.com/gtema/openstack/pull/1435))
- Fix i32/u32 types in few object-store operations ([#1413](https://github.com/gtema/openstack/pull/1413))

### Other

- Fix newly identified typos ([#1455](https://github.com/gtema/openstack/pull/1455))
- *(deps)* Bump httpmock from 0.7.0 to 0.8.0 ([#1444](https://github.com/gtema/openstack/pull/1444))

## [0.22.1](https://github.com/gtema/openstack/compare/openstack_sdk-v0.22.0...openstack_sdk-v0.22.1) - 2025-09-07

### Added

- Workaround BS quota api path issues ([#1404](https://github.com/gtema/openstack/pull/1404))
- Add response key hack to the BS quota resources ([#1397](https://github.com/gtema/openstack/pull/1397))
- Capture request-id in the OpenStack API error ([#1391](https://github.com/gtema/openstack/pull/1391))

### Other

- Rename the v3federation to v4federation ([#1388](https://github.com/gtema/openstack/pull/1388))
- *(deps)* Bump hyper from 1.6.0 to 1.7.0 ([#1377](https://github.com/gtema/openstack/pull/1377))
- Address new linter warning (MISMATCHED_LIFETIME_SYNTAXES) ([#1371](https://github.com/gtema/openstack/pull/1371))
- Address some 1.89 clippy warnings ([#1369](https://github.com/gtema/openstack/pull/1369))

## [0.22.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.21.4...openstack_sdk-v0.22.0) - 2025-07-28

### Added

- Fix octavia operations with empty response body ([#1358](https://github.com/gtema/openstack/pull/1358))
- Add header query params to dns list operations ([#1349](https://github.com/gtema/openstack/pull/1349))

### Other

- [**breaking**] Change signature for adding request headers ([#1356](https://github.com/gtema/openstack/pull/1356))

## [0.21.4](https://github.com/gtema/openstack/compare/openstack_sdk-v0.21.3...openstack_sdk-v0.21.4) - 2025-07-11

### Added

- Add `--auth-helper-cmd` for external AuthHelper ([#1343](https://github.com/gtema/openstack/pull/1343))
- Drop connection_name from the AuthHelper ([#1342](https://github.com/gtema/openstack/pull/1342))
- Implement CloudConfig construction from env ([#1339](https://github.com/gtema/openstack/pull/1339))
- Add support for the oidcaccesstoken authentication ([#1332](https://github.com/gtema/openstack/pull/1332))
- Introduce authentication helper ([#1329](https://github.com/gtema/openstack/pull/1329))
- Add future federation login support ([#1319](https://github.com/gtema/openstack/pull/1319))
- Make image.locations.metadata not required ([#1318](https://github.com/gtema/openstack/pull/1318))
- Improve support for array with prefixItems ([#1317](https://github.com/gtema/openstack/pull/1317))
- Ensure schemas are not duplicated ([#1311](https://github.com/gtema/openstack/pull/1311))

## [0.21.3](https://github.com/gtema/openstack/compare/openstack_sdk-v0.21.2...openstack_sdk-v0.21.3) - 2025-06-07

### Added

- Use operation_type when operation_name is empty ([#1284](https://github.com/gtema/openstack/pull/1284))
- Improve service discovery (hopefully) ([#1274](https://github.com/gtema/openstack/pull/1274))

### Fixed

- Make catalog more permissive ([#1291](https://github.com/gtema/openstack/pull/1291))

## [0.21.2](https://github.com/gtema/openstack/compare/openstack_sdk-v0.21.1...openstack_sdk-v0.21.2) - 2025-05-28

### Added

- Make openapi specs reproducible ([#1244](https://github.com/gtema/openstack/pull/1244))

### Fixed

- Fix dns qp marker parameter name ([#1268](https://github.com/gtema/openstack/pull/1268))

### Other

- Add global clippy config ([#1252](https://github.com/gtema/openstack/pull/1252))

## [0.21.1](https://github.com/gtema/openstack/compare/openstack_sdk-v0.21.0...openstack_sdk-v0.21.1) - 2025-05-18

### Added

- Hopefully address nested structures renaming race ([#1237](https://github.com/gtema/openstack/pull/1237))
- Add cascade QP for delete octavia loadbalancer ([#1204](https://github.com/gtema/openstack/pull/1204))

### Fixed

- Address explicit nullable types in network ([#1226](https://github.com/gtema/openstack/pull/1226))

### Other

- Vendor token auth endpoint ([#1236](https://github.com/gtema/openstack/pull/1236))
- Fix typos in parameter names ([#1203](https://github.com/gtema/openstack/pull/1203))
- Initialize mock testing ([#1202](https://github.com/gtema/openstack/pull/1202))

## [0.21.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.20.1...openstack_sdk-v0.21.0) - 2025-05-05

### Added

- Add basic error reporting helper ([#1173](https://github.com/gtema/openstack/pull/1173))
- Switch cli to openstack_types ([#1158](https://github.com/gtema/openstack/pull/1158))
- Switch tui and cli to openstack_types ([#1148](https://github.com/gtema/openstack/pull/1148))
- Use dedicated deser helpers in response types ([#1142](https://github.com/gtema/openstack/pull/1142))

### Fixed

- Fix few nova response schemas ([#1175](https://github.com/gtema/openstack/pull/1175))

### Other

- Add trace message of config file being used ([#1185](https://github.com/gtema/openstack/pull/1185))
- Cleanup unused code ([#1168](https://github.com/gtema/openstack/pull/1168))

## [0.20.1](https://github.com/gtema/openstack/compare/openstack_sdk-v0.20.0...openstack_sdk-v0.20.1) - 2025-04-05

### Added

- Convert to FakeOpenStackClient in tests ([#1115](https://github.com/gtema/openstack/pull/1115))
- *(test)* Introduce FakeOpenStackClient ([#1114](https://github.com/gtema/openstack/pull/1114))
- Import IntString from openstack_sdk ([#1112](https://github.com/gtema/openstack/pull/1112))
- Introduce common response type helpers ([#1109](https://github.com/gtema/openstack/pull/1109))

### Other

- Bundled update of deps ([#1105](https://github.com/gtema/openstack/pull/1105))

## [0.20.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.19.0...openstack_sdk-v0.20.0) - 2025-03-29

### Added

- Make sensitive fields be SecretString ([#1093](https://github.com/gtema/openstack/pull/1093))
- Address data sensitivity ([#1083](https://github.com/gtema/openstack/pull/1083))
- Replace wrong simplification of vec parameters ([#1080](https://github.com/gtema/openstack/pull/1080))
- Replace imported protocol schema ([#1079](https://github.com/gtema/openstack/pull/1079))

### Fixed

- Handle missing token in the auth response ([#1078](https://github.com/gtema/openstack/pull/1078))

## [0.19.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.18.0...openstack_sdk-v0.19.0) - 2025-03-14

### Added

- Actually start building magnum code ([#1039](https://github.com/gtema/openstack/pull/1039))
- Fix network external_gateway_info schema ([#1038](https://github.com/gtema/openstack/pull/1038))
- Initialize magnum service structure ([#1033](https://github.com/gtema/openstack/pull/1033))
- New generated content ([#1009](https://github.com/gtema/openstack/pull/1009))
- Ensure generated TUI responses are pub ([#1006](https://github.com/gtema/openstack/pull/1006))
- Drop role assignment schema hardcode ([#1005](https://github.com/gtema/openstack/pull/1005))

### Other

- Upgrade to bincode2 ([#1063](https://github.com/gtema/openstack/pull/1063))

## [0.18.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.17.0...openstack_sdk-v0.18.0) - 2025-02-02

### Added

- Synchronize identity schemas (#945)
- Add get_auth_state method to obtain auth status (#937)

### Other

- Update dependencies (#940)

## [0.17.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.16.0...openstack_sdk-v0.17.0) - 2025-01-17

### Added

- Synchronize code with OpenAPIs (#924)
- Prepare switch to generated tui code (#880)
- Start building parts of TUI (#876)
- Adapt few compute result schema changes (#871)
- Update identity schemas (#870)
- Adapt identity schemas (#868)

### Fixed

- Respect region_name set in the config (#919)

## [0.16.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.15.0...openstack_sdk-v0.16.0) - 2024-12-13

### Added

- Fix LB failover schemas (#857)
- Add support for system scope (#828)
- Colorize output rows based on the entity status (#824)

### Other

- Get rid of `to_string` where possible (#844)
- Split metadata into independent services (#843)
- Address another clippy suggestion in sdk (#842)

## [0.15.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.14.1...openstack_sdk-v0.15.0) - 2024-12-01

### Added

- Add pagination QP to octavia resources ([#816](https://github.com/gtema/openstack/pull/816))
- Address clippy suggestions ([#813](https://github.com/gtema/openstack/pull/813))
- Add loadbalancer_id QP to octavia pools ([#809](https://github.com/gtema/openstack/pull/809))
- Add octavia query parameters ([#808](https://github.com/gtema/openstack/pull/808))
- Synchronize generated content ([#806](https://github.com/gtema/openstack/pull/806))

### Fixed

- Auth with project_id and no domain info set ([#815](https://github.com/gtema/openstack/pull/815))

### Other

- Address clippy complains ([#812](https://github.com/gtema/openstack/pull/812))

## [0.14.1](https://github.com/gtema/openstack/compare/openstack_sdk-v0.14.0...openstack_sdk-v0.14.1) - 2024-11-22

### Added

- Use Array for serialized param instead of Set ([#774](https://github.com/gtema/openstack/pull/774))
- Make sort_key and sort_dir in neutron array ([#769](https://github.com/gtema/openstack/pull/769))

## [0.14.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.13.1...openstack_sdk-v0.14.0) - 2024-11-15

### Added

- Add `--timing` argument ([#731](https://github.com/gtema/openstack/pull/731))
- Update dependencies ([#722](https://github.com/gtema/openstack/pull/722))
- New content for placement ([#720](https://github.com/gtema/openstack/pull/720))
- Restore generating image service code ([#716](https://github.com/gtema/openstack/pull/716))
- Prepare placement skeleton ([#710](https://github.com/gtema/openstack/pull/710))
- Incorporate updated network schemas

### Fixed

- Fix codegeneration for placement esoterics ([#738](https://github.com/gtema/openstack/pull/738))

### Other

- Optimize code addressing new clippy suggestions ([#717](https://github.com/gtema/openstack/pull/717))
- *(deps)* update crate-ci/typos action to v1.27.0 ([#704](https://github.com/gtema/openstack/pull/704))

## [0.13.1](https://github.com/gtema/openstack/compare/openstack_sdk-v0.13.0...openstack_sdk-v0.13.1) - 2024-10-29

### Other

- Update dependencies ([#691](https://github.com/gtema/openstack/pull/691))

## [0.13.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.12.0...openstack_sdk-v0.13.0) - 2024-10-11

### Added

- Fix dns schema mapping names ([#648](https://github.com/gtema/openstack/pull/648))
- Regenerate identity.project ([#646](https://github.com/gtema/openstack/pull/646))
- Extend Designate schemas ([#642](https://github.com/gtema/openstack/pull/642))
- Update identity.credentials schema ([#643](https://github.com/gtema/openstack/pull/643))

### Fixed

- Fix dns recordset schema ([#647](https://github.com/gtema/openstack/pull/647))

## [0.12.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.11.2...openstack_sdk-v0.12.0) - 2024-10-04

### Added

- Enable dns zone/recordset commands ([#632](https://github.com/gtema/openstack/pull/632))
- Add dns zone/recordset query parameters ([#634](https://github.com/gtema/openstack/pull/634))
- Start building DNS bindings ([#628](https://github.com/gtema/openstack/pull/628))
- add the ability to specify the configs to load via a builder ([#619](https://github.com/gtema/openstack/pull/619))
- Initialize the DNS service support ([#620](https://github.com/gtema/openstack/pull/620))
- Add support for --os-client-config-file ([#611](https://github.com/gtema/openstack/pull/611))

### Fixed

- Address find when GET return 400 ([#631](https://github.com/gtema/openstack/pull/631))

### Other

- *(deps)* update crate-ci/typos action to v1.25.0 ([#624](https://github.com/gtema/openstack/pull/624))

## [0.11.2](https://github.com/gtema/openstack/compare/openstack_sdk-v0.11.1...openstack_sdk-v0.11.2) - 2024-09-28

### Added

- Improve crate (interface) documentation ([#583](https://github.com/gtema/openstack/pull/583))
- Rework doc building ([#568](https://github.com/gtema/openstack/pull/568))

### Other

- Further doc clarifications ([#584](https://github.com/gtema/openstack/pull/584))

## [0.11.1](https://github.com/gtema/openstack/compare/openstack_sdk-v0.11.0...openstack_sdk-v0.11.1) - 2024-09-20

### Added

- Use all resource names for path param naming ([#549](https://github.com/gtema/openstack/pull/549))

### Fixed

- Reset catalog on reauth ([#555](https://github.com/gtema/openstack/pull/555))

## [0.11.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.10.0...openstack_sdk-v0.11.0) - 2024-09-13

### Added

- *(cli)* Interactive cloud connection ([#532](https://github.com/gtema/openstack/pull/532))
- Add resource link in path parameters ([#507](https://github.com/gtema/openstack/pull/507))
- *(sdk)* Add find_by_name method ([#505](https://github.com/gtema/openstack/pull/505))

## [0.10.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.9.0...openstack_sdk-v0.10.0) - 2024-08-23

### Added
- Start Terminal User Interface project ([#470](https://github.com/gtema/openstack/pull/470))
- Add network resource pagination and sorting ([#469](https://github.com/gtema/openstack/pull/469))
- New generated content ([#468](https://github.com/gtema/openstack/pull/468))
- Add list of available connections ([#465](https://github.com/gtema/openstack/pull/465))
- Add support for placement microversion ([#463](https://github.com/gtema/openstack/pull/463))

### Other
- Update compute.floatingip ([#461](https://github.com/gtema/openstack/pull/461))

## [0.9.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.8.0...openstack_sdk-v0.9.0) - 2024-08-16

### Added
- New generated content ([#444](https://github.com/gtema/openstack/pull/444))
- New generated content ([#424](https://github.com/gtema/openstack/pull/424))

### Other
- Add Eq/PartialEq derives in some types ([#446](https://github.com/gtema/openstack/pull/446))
- Remove unused code ([#445](https://github.com/gtema/openstack/pull/445))

## [0.8.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.7.0...openstack_sdk-v0.8.0) - 2024-08-01

### Added
- New generated content ([#401](https://github.com/gtema/openstack/pull/401))
- Enable security_groups command ([#393](https://github.com/gtema/openstack/pull/393))

### Fixed
- Fix certain network.SG properties ([#398](https://github.com/gtema/openstack/pull/398))

### Other
- Regenerate block-storage resources ([#397](https://github.com/gtema/openstack/pull/397))
- Address some warning of newest rust ([#395](https://github.com/gtema/openstack/pull/395))
- Regenerate load-balancer resources ([#388](https://github.com/gtema/openstack/pull/388))
- Regenerate compute resources ([#389](https://github.com/gtema/openstack/pull/389))
- Regenerate identity resource ([#387](https://github.com/gtema/openstack/pull/387))
- Regenerate network resources ([#386](https://github.com/gtema/openstack/pull/386))

## [0.7.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.6.1...openstack_sdk-v0.7.0) - 2024-07-27

### Added
- *(deps)* Drop anyhow dependency ([#368](https://github.com/gtema/openstack/pull/368))
- *(cli)* Start switch to eyre for error handling ([#357](https://github.com/gtema/openstack/pull/357))

### Other
- *(deps)* Update dependencies ([#367](https://github.com/gtema/openstack/pull/367))

## [0.6.1](https://github.com/gtema/openstack/compare/openstack_sdk-v0.6.0...openstack_sdk-v0.6.1) - 2024-07-15

### Added
- Add `container prune` command ([#333](https://github.com/gtema/openstack/pull/333))

### Fixed
- *(pagination)* Fix pagination when using iter ([#332](https://github.com/gtema/openstack/pull/332))

## [0.6.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.5.2...openstack_sdk-v0.6.0) - 2024-07-05

### Added
- Allow overriding project in cli ([#313](https://github.com/gtema/openstack/pull/313))
- Allow skipping SSL verification ([#309](https://github.com/gtema/openstack/pull/309))

### Fixed
- *(pagination)* Address new cornercase in pagination ([#312](https://github.com/gtema/openstack/pull/312))
- *(auth)* Deal with InvalidPort in discovery doc ([#311](https://github.com/gtema/openstack/pull/311))

### Other
- Absent state file is not a warning ([#315](https://github.com/gtema/openstack/pull/315))

## [0.5.2](https://github.com/gtema/openstack/compare/openstack_sdk-v0.5.1...openstack_sdk-v0.5.2) - 2024-06-27

### Added
- *(ssl)* Add possibility to add custom root SSL ca ([#293](https://github.com/gtema/openstack/pull/293))

### Fixed
- Repair endpoint url construction for object ([#295](https://github.com/gtema/openstack/pull/295))

## [0.5.1](https://github.com/gtema/openstack/compare/openstack_sdk-v0.5.0...openstack_sdk-v0.5.1) - 2024-06-17

### Added
- *(sdk)* Add api version into RestEndpoint ([#241](https://github.com/gtema/openstack/pull/241))
- Add domain commands implementation ([#233](https://github.com/gtema/openstack/pull/233))
- *(sdk)* Add possibility to skip version discovery ([#227](https://github.com/gtema/openstack/pull/227))
- *(sdk)* Rework service catalog processing ([#225](https://github.com/gtema/openstack/pull/225))
- *(sdk)* Use 'Endpoint' struct for endpoint overrides ([#216](https://github.com/gtema/openstack/pull/216))
- *(sdk)* Start consuming service_authority ([#215](https://github.com/gtema/openstack/pull/215))
- *(sdk)* Deduplicate endpoint construction method ([#214](https://github.com/gtema/openstack/pull/214))
- *(sdk)* Add Endpoint struct ([#213](https://github.com/gtema/openstack/pull/213))
- *(sdk)* Add service authority data ([#212](https://github.com/gtema/openstack/pull/212))

### Other
- *(features)* Renerate code fixing sdk crate features ([#240](https://github.com/gtema/openstack/pull/240))
- *(error)* Improve discovery error ([#237](https://github.com/gtema/openstack/pull/237))
- *(sdk)* Get rid of anyhow in openstack_sdk ([#228](https://github.com/gtema/openstack/pull/228))
- --- ([#211](https://github.com/gtema/openstack/pull/211))

## [0.5.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.4.0...openstack_sdk-v0.5.0) - 2024-05-07

### Added
- Add volume.qos-spec resources ([#196](https://github.com/gtema/openstack/pull/196))
- Add volume.az resource ([#194](https://github.com/gtema/openstack/pull/194))
- Add volume.cluster resource ([#192](https://github.com/gtema/openstack/pull/192))
- Add cinder volume_transfer resources ([#187](https://github.com/gtema/openstack/pull/187))
- Add volume.manageable_XXX resources ([#175](https://github.com/gtema/openstack/pull/175))
- Add volume.default-types ([#173](https://github.com/gtema/openstack/pull/173))
- Add volume.extension ([#167](https://github.com/gtema/openstack/pull/167))
- add volume.host
- add volume.group-snapshots
- add volume.snapshot
- implement volume.attachment
- add volume.limit
- add volume.message
- add volume.resource-filters implementation

### Other
- *(docs)* Add minor specifications into the readme ([#195](https://github.com/gtema/openstack/pull/195))
- *(lint)* Apply fresh clippy suggestions ([#193](https://github.com/gtema/openstack/pull/193))
- *(qa)* Initialize fuzzing ([#191](https://github.com/gtema/openstack/pull/191))
- *(ci)* Update dependencies ([#190](https://github.com/gtema/openstack/pull/190))
- *(test)* Introduce features ([#176](https://github.com/gtema/openstack/pull/176))
- add volume.group-type schemas
- fix code scanning warning
- Merge pull request [#153](https://github.com/gtema/openstack/pull/153) from gtema/gtema-patch-2
- Update documentation
- *(deps)* bump hyper from 1.2.0 to 1.3.0

## [0.4.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.3.0...openstack_sdk-v0.4.0) - 2024-04-05

### Added
- Add LoadBalancer
- regenerate code with latest generator changes
- *(volume)* cover block-storage backup

### Other
- drop serde_yaml dependency
- Merge pull request [#113](https://github.com/gtema/openstack/pull/113) from gtema/deps
- update http/reqwest/hyper lib

## [0.3.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.2.0...openstack_sdk-v0.3.0) - 2024-03-15

### Added
- add autogenerated functional tests
- add image.metadef implementation
- improve image docstrings
- *(network)* enable volume type enctyption commands
- enable router interface/routes/gateways operations
- implement router {add,remove}_router_interface
- add identity group resources
- *(identity)* extend role commands
- *(identity)* Add role-assignment list command

### Other
- preparation changes for image.metadef
- replace deprecated chrono::Duration::days call
- reorg integration tests
- sort struct fields alphabetically
- *(deps)* bump open from 5.0.1 to 5.1.1
- remove few unnecessary clone invocations
- fix role responses

## [0.2.0](https://github.com/gtema/openstack/compare/openstack_sdk-v0.1.1...openstack_sdk-v0.2.0) - 2024-02-23

### Added
- split out scope into separate module
- *(auth)* Add support for auth with application credentials
- add func tests verifying connection
- further modularilze sdk
- split OpenStack client module

### Fixed
- *(sdk)* flatten _properties of extensible structs
- respect endpoint_override for missing catalog entry
- Respect server defaults for pagination

### Other
- switch to caret requirements syntax
- further improve comments
- better pre-format comments
- further modularize auth plugins
- Merge pull request [#55](https://github.com/gtema/openstack/pull/55) from gtema/dependabot/cargo/derive_builder-0.20.0

## [0.1.1](https://github.com/gtema/openstack/compare/openstack_sdk-v0.1.0...openstack_sdk-v0.1.1) - 2024-02-16

### Added
- *(docs)* Improve documents structure
- *(auth)* Enable WebSSO authentication

### Fixed
- ensure auth cache is enabled by default

### Other
- Revert "chore: release"
- release
- minor reorg in cargo manifests
