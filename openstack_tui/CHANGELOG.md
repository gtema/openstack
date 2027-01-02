# Changelog
All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.16.0](https://github.com/gtema/openstack/compare/openstack_tui-v0.15.0...openstack_tui-v0.16.0) - 2027-01-02

### Added

- *(tui)* Enable/disable projects and domains ([#2307](https://github.com/gtema/openstack/pull/2307))
- *(tui)* Add identity enable/disable requests ([#2305](https://github.com/gtema/openstack/pull/2305))
- *(tui)* Add floating ip views and filters ([#2288](https://github.com/gtema/openstack/pull/2288))
- Bootstrap sdk/cli for 4 new services ([#2241](https://github.com/gtema/openstack/pull/2241))

### Fixed

- *(openapi)* Keep DNS list parameters apart ([#2337](https://github.com/gtema/openstack/pull/2337))
- *(rust-sdk)* Unwrap status pointer for --wait ([#2320](https://github.com/gtema/openstack/pull/2320))
- *(tui)* Keep input responsive during listing ([#2301](https://github.com/gtema/openstack/pull/2301))
- *(cinder)* Vendored schemas ([#2251](https://github.com/gtema/openstack/pull/2251))
- *(cli)* Output secret payload and run tests ([#2310](https://github.com/gtema/openstack/pull/2310))
- *(sdk)* Select endpoint by major version ([#2309](https://github.com/gtema/openstack/pull/2309))

### Other

- *(rust-tui)* Update user.modify metadata ([#2321](https://github.com/gtema/openstack/pull/2321))

## [0.15.0](https://github.com/gtema/openstack/compare/openstack_tui-v0.14.0...openstack_tui-v0.15.0) - 2026-12-07

### Added

- Enable network.trunk resource ([#2195](https://github.com/gtema/openstack/pull/2195))
- *(tui)* Display quota usage for more services ([#2178](https://github.com/gtema/openstack/pull/2178))
- *(config)* Add contexts.yaml support ([#2135](https://github.com/gtema/openstack/pull/2135))

### Fixed

- Tui quotas missed project_name ([#2189](https://github.com/gtema/openstack/pull/2189))

### Other

- Address clippy warnings ([#2133](https://github.com/gtema/openstack/pull/2133))
- [**breaking**] Replace chrono with jiff ([#2132](https://github.com/gtema/openstack/pull/2132))

## [0.14.0](https://github.com/gtema/openstack/compare/openstack_tui-v0.13.8...openstack_tui-v0.14.0) - 2026-11-12

### Added

- *(tui)* Add Ctrl-E header toggle ([#2100](https://github.com/gtema/openstack/pull/2100))
- *(tui)* Add search in resource tables ([#2014](https://github.com/gtema/openstack/pull/2014))

### Fixed

- Handle missing service version ([#1987](https://github.com/gtema/openstack/pull/1987))

### Other

- Drop use of lazy-static ([#2112](https://github.com/gtema/openstack/pull/2112))
- *(tui)* Replace serde_yaml with yaml_serde ([#2035](https://github.com/gtema/openstack/pull/2035))

## [0.13.8](https://github.com/gtema/openstack/compare/openstack_tui-v0.13.7...openstack_tui-v0.13.8) - 2026-09-07

### Added

- *(rust-tui)* Enable ResourceBehaviour for next services ([#1975](https://github.com/gtema/openstack/pull/1975))
- *(tui)* Wire SG create/update/delete via editor ([#1939](https://github.com/gtema/openstack/pull/1939))
- *(tui)* Further work for editor ([#1936](https://github.com/gtema/openstack/pull/1936))
- *(rust)* Emit BODY_SCHEMA const on request structs ([#1935](https://github.com/gtema/openstack/pull/1935))
- *(tui)* Implement editor_template for sgr create ([#1931](https://github.com/gtema/openstack/pull/1931))
- Implement "waitable" interface for rust ([#1929](https://github.com/gtema/openstack/pull/1929))
- *(tui)* Broadcast actions to all components ([#1922](https://github.com/gtema/openstack/pull/1922))
- *(tui)* Add --cloud-config-from-env flag ([#1921](https://github.com/gtema/openstack/pull/1921))
- Add microversion negotiation strategy to RestClient ([#1918](https://github.com/gtema/openstack/pull/1918))
- *(tui)* Remove dynamic_item from generated code ([#1919](https://github.com/gtema/openstack/pull/1919))
- Source ColumnSpec from config.yaml ([#1915](https://github.com/gtema/openstack/pull/1915))
- *(tui)* Dynamic Value+ColumnSpec items ([#1914](https://github.com/gtema/openstack/pull/1914))
- *(tui)* Dispatch item deser per negotiated version ([#1903](https://github.com/gtema/openstack/pull/1903))
- Surface negotiated microversion end to end ([#1902](https://github.com/gtema/openstack/pull/1902))
- *(tui)* Complete ResourceBehaviour tier for network ([#1901](https://github.com/gtema/openstack/pull/1901))
- *(tui)* Generate ResourceBehaviour mechanical tier ([#1900](https://github.com/gtema/openstack/pull/1900))
- *(tui)* Replace per-resource Mode variants ([#1892](https://github.com/gtema/openstack/pull/1892))
- Stream paginated list responses via iter_async ([#1885](https://github.com/gtema/openstack/pull/1885))
- *(sdk)* Start populating max_ver and min_ver ([#1881](https://github.com/gtema/openstack/pull/1881))
- Adapt codegen to use min ver suffix ([#1870](https://github.com/gtema/openstack/pull/1870))
- *(sdk)* Add background token auto-renewal ([#1859](https://github.com/gtema/openstack/pull/1859))
- Add region switching support ([#1820](https://github.com/gtema/openstack/pull/1820))

### Fixed

- Dispatch response schema by resolved microversion ([#1945](https://github.com/gtema/openstack/pull/1945))
- *(tui)* Retry external-editor loop on bad YAML ([#1930](https://github.com/gtema/openstack/pull/1930))
- Use current MV when max is not set ([#1920](https://github.com/gtema/openstack/pull/1920))
- *(tui)* Remove unsafe pointer cast in confirm popup ([#1893](https://github.com/gtema/openstack/pull/1893))
- *(tui)* Error handling, data cleanup, concurrency ([#1862](https://github.com/gtema/openstack/pull/1862))
- *(tui)* Restore functionality ([#1830](https://github.com/gtema/openstack/pull/1830))
- *(tui)* Fix cloud and project select popups ([#1819](https://github.com/gtema/openstack/pull/1819))
- *(auth-core)* Improve auth-core quality ([#1794](https://github.com/gtema/openstack/pull/1794))

### Other

- *(tui)* Forward block_storage to gen ResourceBehaviour ([#1977](https://github.com/gtema/openstack/pull/1977))
- *(tui)* Forward identity to gen ResourceBehaviour ([#1976](https://github.com/gtema/openstack/pull/1976))
- *(tui)* Forward load_balancer to gen ResourceBehaviour ([#1978](https://github.com/gtema/openstack/pull/1978))
- Propagate ConfirmableRequest through enums ([#1943](https://github.com/gtema/openstack/pull/1943))
- *(tui)* Replace StructTable with Value rendering ([#1917](https://github.com/gtema/openstack/pull/1917))
- *(tui)* Extract mechanical ResourceBehaviour tier ([#1898](https://github.com/gtema/openstack/pull/1898))
- *(tui)* Wrap remaining resources' wiring ([#1896](https://github.com/gtema/openstack/pull/1896))
- *(tui)* Wrap security_group(_rule) wiring ([#1895](https://github.com/gtema/openstack/pull/1895))
- *(tui)* Cross-check view keys ([#1894](https://github.com/gtema/openstack/pull/1894))
- Apply clippy 1.97 ([#1847](https://github.com/gtema/openstack/pull/1847))
- Migrate to GenericResourceView pattern ([#1818](https://github.com/gtema/openstack/pull/1818))
- *(tui)* Extract GenericResourceView ([#1814](https://github.com/gtema/openstack/pull/1814))
- *(tui)* Implement FuzzySelect and Popup widget ([#1813](https://github.com/gtema/openstack/pull/1813))
- Address clippy issues ([#1799](https://github.com/gtema/openstack/pull/1799))
- Consolidate auth/catalog/state into SessionContext ([#1789](https://github.com/gtema/openstack/pull/1789))

## [0.13.7](https://github.com/gtema/openstack/compare/openstack_tui-v0.13.6...openstack_tui-v0.13.7) - 2026-06-01

### Other

- update Cargo.lock dependencies

## [0.13.6](https://github.com/gtema/openstack/compare/openstack_tui-v0.13.5...openstack_tui-v0.13.6) - 2026-05-14

### Added

- Start respecting MV response candidates ([#1744](https://github.com/gtema/openstack/pull/1744))
- Sync changes from codegenerator ([#1662](https://github.com/gtema/openstack/pull/1662))
- Update to 2024 rust edition ([#1658](https://github.com/gtema/openstack/pull/1658))

### Other

- *(deps)* Bump strum from 0.27.2 to 0.28.0 ([#1652](https://github.com/gtema/openstack/pull/1652))
- Adapt to the newer release of typos ([#1639](https://github.com/gtema/openstack/pull/1639))

## [0.13.4](https://github.com/gtema/openstack/compare/openstack_tui-v0.13.3...openstack_tui-v0.13.4) - 2026-01-16

### Other

- Upgrade ratatui version ([#1609](https://github.com/gtema/openstack/pull/1609))
- *(deps)* Bump signal-hook from 0.3.18 to 0.4.1 ([#1589](https://github.com/gtema/openstack/pull/1589))
- Add dependency badge to readme ([#1578](https://github.com/gtema/openstack/pull/1578))
- Apply new clippy fixes ([#1574](https://github.com/gtema/openstack/pull/1574))

## [0.13.3](https://github.com/gtema/openstack/compare/openstack_tui-v0.13.2...openstack_tui-v0.13.3) - 2025-11-19

### Added

- Cleanup openstack_tui from unwrap and expect use ([#1508](https://github.com/gtema/openstack/pull/1508))

### Other

- Drop json5 feature of config crate ([#1525](https://github.com/gtema/openstack/pull/1525))
- Periodic content sync ([#1501](https://github.com/gtema/openstack/pull/1501))

## [0.13.2](https://github.com/gtema/openstack/compare/openstack_tui-v0.13.1...openstack_tui-v0.13.2) - 2025-10-14

### Added

- Add create security group rule support ([#1470](https://github.com/gtema/openstack/pull/1470))
- Prepare generation of create types for tui ([#1468](https://github.com/gtema/openstack/pull/1468))
- Add support for token restrictions ([#1458](https://github.com/gtema/openstack/pull/1458))
- Enable security group rule deletion ([#1439](https://github.com/gtema/openstack/pull/1439))
- Improve openapi type conversion ([#1412](https://github.com/gtema/openstack/pull/1412))

### Other

- Fix newly identified typos ([#1455](https://github.com/gtema/openstack/pull/1455))

## [0.13.1](https://github.com/gtema/openstack/compare/openstack_tui-v0.13.0...openstack_tui-v0.13.1) - 2025-09-07

### Other

- Address new linter warning (MISMATCHED_LIFETIME_SYNTAXES) ([#1371](https://github.com/gtema/openstack/pull/1371))
- Address some 1.89 clippy warnings ([#1369](https://github.com/gtema/openstack/pull/1369))

## [0.13.0](https://github.com/gtema/openstack/compare/openstack_tui-v0.12.4...openstack_tui-v0.13.0) - 2025-07-28

### Other

- update Cargo.toml dependencies

## [0.12.4](https://github.com/gtema/openstack/compare/openstack_tui-v0.12.3...openstack_tui-v0.12.4) - 2025-07-11

### Added

- Drop connection_name from the AuthHelper ([#1342](https://github.com/gtema/openstack/pull/1342))
- Use the new AuthHelper in cli and tui ([#1330](https://github.com/gtema/openstack/pull/1330))
- Improve support for array with prefixItems ([#1317](https://github.com/gtema/openstack/pull/1317))
- Ensure schemas are not duplicated ([#1311](https://github.com/gtema/openstack/pull/1311))

### Other

- Another missed case to disable param ([#1310](https://github.com/gtema/openstack/pull/1310))
- Prepare update of identity schemas ([#1308](https://github.com/gtema/openstack/pull/1308))

## [0.12.3](https://github.com/gtema/openstack/compare/openstack_tui-v0.12.2...openstack_tui-v0.12.3) - 2025-06-07

### Added

- Allow starting tui with custom clouds.yaml ([#1290](https://github.com/gtema/openstack/pull/1290))
- Use operation_type when operation_name is empty ([#1284](https://github.com/gtema/openstack/pull/1284))

## [0.12.2](https://github.com/gtema/openstack/compare/openstack_tui-v0.12.1...openstack_tui-v0.12.2) - 2025-05-28

### Added

- Align config format with cli ([#1266](https://github.com/gtema/openstack/pull/1266))
- Make openapi specs reproducible ([#1244](https://github.com/gtema/openstack/pull/1244))

### Fixed

- Fix dns qp marker parameter name ([#1268](https://github.com/gtema/openstack/pull/1268))

### Other

- Add global clippy config ([#1252](https://github.com/gtema/openstack/pull/1252))

## [0.12.1](https://github.com/gtema/openstack/compare/openstack_tui-v0.12.0...openstack_tui-v0.12.1) - 2025-05-18

### Added

- Add cascade QP for delete octavia loadbalancer ([#1204](https://github.com/gtema/openstack/pull/1204))

## [0.12.0](https://github.com/gtema/openstack/compare/openstack_tui-v0.11.1...openstack_tui-v0.12.0) - 2025-05-05

### Added

- Add basic error reporting helper ([#1173](https://github.com/gtema/openstack/pull/1173))
- Wrap deserialization error into dedicated error ([#1172](https://github.com/gtema/openstack/pull/1172))
- Add instance_uuid to the instance action schema ([#1160](https://github.com/gtema/openstack/pull/1160))
- Switch cli to openstack_types ([#1158](https://github.com/gtema/openstack/pull/1158))
- Switch tui and cli to openstack_types ([#1148](https://github.com/gtema/openstack/pull/1148))

### Fixed

- Fix few nova response schemas ([#1175](https://github.com/gtema/openstack/pull/1175))

### Other

- Cleanup unused code ([#1168](https://github.com/gtema/openstack/pull/1168))
- Separate structable into separate repository ([#1145](https://github.com/gtema/openstack/pull/1145))
- *(deps)* Bump crossterm from 0.28.1 to 0.29.0 ([#1128](https://github.com/gtema/openstack/pull/1128))

## [0.11.1](https://github.com/gtema/openstack/compare/openstack_tui-v0.11.0...openstack_tui-v0.11.1) - 2025-04-05

### Added

- Add original json data to the error ([#1113](https://github.com/gtema/openstack/pull/1113))
- Import IntString from openstack_sdk ([#1112](https://github.com/gtema/openstack/pull/1112))

### Other

- Update cli and tui to 2024 edition ([#990](https://github.com/gtema/openstack/pull/990))

## [0.11.0](https://github.com/gtema/openstack/compare/openstack_tui-v0.10.0...openstack_tui-v0.11.0) - 2025-03-29

### Added

- Switch to generated response structs ([#1007](https://github.com/gtema/openstack/pull/1007))
- Replace wrong simplification of vec parameters ([#1080](https://github.com/gtema/openstack/pull/1080))

## [0.10.0](https://github.com/gtema/openstack/compare/openstack_tui-v0.9.5...openstack_tui-v0.10.0) - 2025-03-14

### Added

- Add required to compute service responses ([#1011](https://github.com/gtema/openstack/pull/1011))
- BS volume bootable parameter is a string ([#1010](https://github.com/gtema/openstack/pull/1010))
- New generated content ([#1009](https://github.com/gtema/openstack/pull/1009))
- Ensure generated TUI responses are pub ([#1006](https://github.com/gtema/openstack/pull/1006))
- Drop role assignment schema hardcode ([#1005](https://github.com/gtema/openstack/pull/1005))
- Reconnect when token expired ([#989](https://github.com/gtema/openstack/pull/989))
- Send response action also for delete events ([#954](https://github.com/gtema/openstack/pull/954))
- Adapt clippy run to include bin targets ([#948](https://github.com/gtema/openstack/pull/948))

### Fixed

- Discover block-storage endpoint in the TUI ([#992](https://github.com/gtema/openstack/pull/992))

### Other

- *(deps)* Bump strum from 0.26.3 to 0.27.0 ([#965](https://github.com/gtema/openstack/pull/965))
- Implement user deletion ([#952](https://github.com/gtema/openstack/pull/952))

## [0.9.5](https://github.com/gtema/openstack/compare/openstack_tui-v0.9.4...openstack_tui-v0.9.5) - 2025-02-02

### Added

- Generate TUI response structure (#946)
- Synchronize identity schemas (#945)

### Other

- Split tui into lib and bin (#947)
- Remove deny unused in tui (#943)

## [0.9.4](https://github.com/gtema/openstack/compare/openstack_tui-v0.9.3...openstack_tui-v0.9.4) - 2025-01-17

### Added

- Synchronize code with OpenAPIs (#924)
- *(tui)* Implement views configuration (#905)
- Prepare switch to generated tui code (#880)
- Start building parts of TUI (#876)

### Fixed

- Fix few tui generated code issues (#877)

## [0.9.3](https://github.com/gtema/openstack/compare/openstack_tui-v0.9.2...openstack_tui-v0.9.3) - 2024-12-13

### Added

- Colorize output rows based on the entity status (#824)

### Other

- Modularize cloud_worker (#858)

## [0.9.2](https://github.com/gtema/openstack/compare/openstack_tui-v0.9.1...openstack_tui-v0.9.2) - 2024-12-01

### Added

- Add loadbalancer_id QP to octavia pools ([#809](https://github.com/gtema/openstack/pull/809))
- Add octavia query parameters ([#808](https://github.com/gtema/openstack/pull/808))
- Add LB views ([#805](https://github.com/gtema/openstack/pull/805))
- Add few basic DNS views ([#803](https://github.com/gtema/openstack/pull/803))
- Add volume and image deletion ([#798](https://github.com/gtema/openstack/pull/798))

### Other

- Address clippy complains ([#812](https://github.com/gtema/openstack/pull/812))
- Prepare for octavia filters ([#807](https://github.com/gtema/openstack/pull/807))

## [0.9.1](https://github.com/gtema/openstack/compare/openstack_tui-v0.9.0...openstack_tui-v0.9.1) - 2024-11-22

### Added

- Enable listing servers of flavor ([#786](https://github.com/gtema/openstack/pull/786))
- Add server deletion ([#782](https://github.com/gtema/openstack/pull/782))
- Separate keybindings into actions and filters ([#781](https://github.com/gtema/openstack/pull/781))
- Add server instance_actions view ([#777](https://github.com/gtema/openstack/pull/777))
- Add few volume views ([#776](https://github.com/gtema/openstack/pull/776))
- Better sort security group rules ([#775](https://github.com/gtema/openstack/pull/775))
- Add routers view ([#773](https://github.com/gtema/openstack/pull/773))
- Make describe a resource action ([#768](https://github.com/gtema/openstack/pull/768))

### Fixed

- Improve responsiveness ([#790](https://github.com/gtema/openstack/pull/790))
- Ensure esc properly work on deep stacks ([#787](https://github.com/gtema/openstack/pull/787))
- Result in instance action event can be null ([#779](https://github.com/gtema/openstack/pull/779))
- Prevent actions when popup is open ([#778](https://github.com/gtema/openstack/pull/778))
- Set proper default column width ([#770](https://github.com/gtema/openstack/pull/770))
- Fill domain name in the domain scope ([#763](https://github.com/gtema/openstack/pull/763))

### Other

- Add VHS tape file to capture TUI sample ([#785](https://github.com/gtema/openstack/pull/785))
- Normalize certain names ([#783](https://github.com/gtema/openstack/pull/783))
- Update the header component ([#780](https://github.com/gtema/openstack/pull/780))
- Re-enable sorting in network ([#771](https://github.com/gtema/openstack/pull/771))
- Improve action names ([#767](https://github.com/gtema/openstack/pull/767))
- Temporary disable sorting in network resources ([#766](https://github.com/gtema/openstack/pull/766))
- Change components map initialization ([#765](https://github.com/gtema/openstack/pull/765))

## [0.9.0](https://github.com/gtema/openstack/compare/openstack_tui-v0.1.6...openstack_tui-v0.9.0) - 2024-11-15

### Added

- Add security group(rules) mode ([#758](https://github.com/gtema/openstack/pull/758))
- Add application credentials mode ([#757](https://github.com/gtema/openstack/pull/757))
- Implement user enable/disable ([#756](https://github.com/gtema/openstack/pull/756))
- Add group_users mode ([#754](https://github.com/gtema/openstack/pull/754))
- Add identity groups view ([#748](https://github.com/gtema/openstack/pull/748))
- Add users view ([#745](https://github.com/gtema/openstack/pull/745))
- Add nova hypervisors and aggregates views ([#743](https://github.com/gtema/openstack/pull/743))
- Minor improvements ([#742](https://github.com/gtema/openstack/pull/742))
- Add network quota ([#740](https://github.com/gtema/openstack/pull/740))

### Fixed

- Clear the describe on reset ([#759](https://github.com/gtema/openstack/pull/759))
- Do not crash when connected with domain_scope ([#746](https://github.com/gtema/openstack/pull/746))
- Reset input when resource select popup closed

### Other

- Better modularize cloud worker services ([#744](https://github.com/gtema/openstack/pull/744))
- Optimize code addressing new clippy suggestions ([#717](https://github.com/gtema/openstack/pull/717))

## [0.1.6](https://github.com/gtema/openstack/compare/openstack_tui-v0.1.5...openstack_tui-v0.1.6) - 2024-10-29

### Fixed

- Fix "down" button on last entry ([#671](https://github.com/gtema/openstack/pull/671))

### Other

- Update ratatui version ([#670](https://github.com/gtema/openstack/pull/670))

## [0.1.5](https://github.com/gtema/openstack/compare/openstack_tui-v0.1.4...openstack_tui-v0.1.5) - 2024-10-11

### Other

- update Cargo.lock dependencies

## [0.1.4](https://github.com/gtema/openstack/compare/openstack_tui-v0.1.3...openstack_tui-v0.1.4) - 2024-10-04

### Other

- *(deps)* Bump unicode-width from 0.1.14 to 0.2.0 ([#615](https://github.com/gtema/openstack/pull/615))
- Drop better/human-panic ([#607](https://github.com/gtema/openstack/pull/607))

## [0.1.3](https://github.com/gtema/openstack/compare/openstack_tui-v0.1.2...openstack_tui-v0.1.3) - 2024-09-28

### Added

- Enable new fuzzy_select component ([#578](https://github.com/gtema/openstack/pull/578))
- Reorganize cloud_worker better ([#577](https://github.com/gtema/openstack/pull/577))
- Add identity.projects view ([#576](https://github.com/gtema/openstack/pull/576))
- Rework doc building ([#568](https://github.com/gtema/openstack/pull/568))

### Fixed

- Repair go back from console output ([#589](https://github.com/gtema/openstack/pull/589))
- Disable pagination limits ([#587](https://github.com/gtema/openstack/pull/587))

## [0.1.2](https://github.com/gtema/openstack/compare/openstack_tui-v0.1.1...openstack_tui-v0.1.2) - 2024-09-20

### Added

- Add all_tenants filter in servers view ([#566](https://github.com/gtema/openstack/pull/566))
- Add project selection ([#556](https://github.com/gtema/openstack/pull/556))
- Separate service methods into traits ([#554](https://github.com/gtema/openstack/pull/554))
- Add initial tui documentation ([#544](https://github.com/gtema/openstack/pull/544))
- Add styling support ([#543](https://github.com/gtema/openstack/pull/543))
- Support "ESC" button to exit from describe ([#541](https://github.com/gtema/openstack/pull/541))

### Fixed

- Process row only when selected ([#565](https://github.com/gtema/openstack/pull/565))
- Update usage view on auth change ([#564](https://github.com/gtema/openstack/pull/564))

## [0.1.1](https://github.com/gtema/openstack/compare/openstack_tui-v0.1.0...openstack_tui-v0.1.1) - 2024-09-13

### Added

- *(tui)* De-duplicate describe view ([#530](https://github.com/gtema/openstack/pull/530))
- *(tui)* Add action to show server console output ([#529](https://github.com/gtema/openstack/pull/529))
- *(tui)* Add scrolling in the resource describe ([#528](https://github.com/gtema/openstack/pull/528))
- *(tui)* Allow starting tui without selected cloud ([#527](https://github.com/gtema/openstack/pull/527))
- Drop vergen from ostui ([#512](https://github.com/gtema/openstack/pull/512))

### Fixed

- Correct autoreplaced `typos` names ([#485](https://github.com/gtema/openstack/pull/485))

### Other

- Update dependencies ([#499](https://github.com/gtema/openstack/pull/499))

## [0.1.0](https://github.com/gtema/openstack/releases/tag/openstack_tui-v0.1.0) - 2024-08-23

### Added
- Start Terminal User Interface project ([#470](https://github.com/gtema/openstack/pull/470))

### Fixed
- Another attempt to repair release of openstack_tui ([#484](https://github.com/gtema/openstack/pull/484))
- Fix changelog of the openstack_tui ([#481](https://github.com/gtema/openstack/pull/481))
- Fix build for openstack_tui ([#479](https://github.com/gtema/openstack/pull/479))

### Other
- release ([#480](https://github.com/gtema/openstack/pull/480))
- Drop release entry for openstack_tui ([#482](https://github.com/gtema/openstack/pull/482))
- release ([#477](https://github.com/gtema/openstack/pull/477))
- release ([#475](https://github.com/gtema/openstack/pull/475))
- *(ci)* Undo release-plz per package ([#476](https://github.com/gtema/openstack/pull/476))

### Added
- Start Terminal User Interface project ([#470](https://github.com/gtema/openstack/pull/470))

### Fixed
- Fix build for openstack_tui ([#479](https://github.com/gtema/openstack/pull/479))
