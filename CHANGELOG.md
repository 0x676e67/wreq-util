# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.2.2](https://github.com/0x676e67/wreq-util/compare/wreq-util-v0.2.1...wreq-util-v0.2.2) - 2026-12-24

### Added

- *(emulate)* add Safari 27.3 profile ([#157](https://github.com/0x676e67/wreq-util/pull/157))
- add Firefox 154, 155 and 162 profiles ([#154](https://github.com/0x676e67/wreq-util/pull/154))
- *(emulate)* add Chrome 157 profile ([#136](https://github.com/0x676e67/wreq-util/pull/136))
- *(ws)* export WebSocketExt and port the wreq examples
- *(ws)* migrate WebSocket support from wreq
- *(dns)* add DNS-over-HTTPS resolver ([#139](https://github.com/0x676e67/wreq-util/pull/139))
- *(emulate)* add Firefox 152 and correct profile settings ([#122](https://github.com/0x676e67/wreq-util/pull/122))
- *(emulate)* add Chrome 154 ([#120](https://github.com/0x676e67/wreq-util/pull/120))
- *(emulate)* add Chrome 153 ([#115](https://github.com/0x676e67/wreq-util/pull/115))
- *(emulate)* Add Chrome 150, 151, 152 ([#107](https://github.com/0x676e67/wreq-util/pull/107))

### Fixed

- send the Android HTTP/2 settings for Firefox on Android ([#155](https://github.com/0x676e67/wreq-util/pull/155))
- *(ws)* match the upgrade token across Connection fields ([#149](https://github.com/0x676e67/wreq-util/pull/149))
- *(ws)* accept all 2xx responses to HTTP/2 Extended CONNECT ([#148](https://github.com/0x676e67/wreq-util/pull/148))
- *(ws)* match WebSocket URI schemes case-insensitively ([#147](https://github.com/0x676e67/wreq-util/pull/147))
- *(ws)* use tungstenite with 32-bit frame length checks ([#146](https://github.com/0x676e67/wreq-util/pull/146))
- *(ci)* align release baseline with published 0.2.1 ([#144](https://github.com/0x676e67/wreq-util/pull/144))
- *(ci)* skip release semver checks for patched dependencies ([#143](https://github.com/0x676e67/wreq-util/pull/143))
- *(dns)* make DoH fallback explicit ([#142](https://github.com/0x676e67/wreq-util/pull/142))
- *(tests)* compare fingerprint JSON fields exactly ([#134](https://github.com/0x676e67/wreq-util/pull/134))
- *(emulate)* preserve version-specific Chrome trust anchor configuration ([#121](https://github.com/0x676e67/wreq-util/pull/121))
- *(emulate)* correct broken User-Agent literals (Edge, Firefox 139, Safari 17.2.1) ([#118](https://github.com/0x676e67/wreq-util/pull/118))
- *(ci)* correct release-plz config path ([#116](https://github.com/0x676e67/wreq-util/pull/116))

### Other

- *(deps)* bump taiki-e/install-action from 2.90.11 to 2.91.3 ([#156](https://github.com/0x676e67/wreq-util/pull/156))
- *(deps)* update typed-builder requirement from 0.23.2 to 0.24.0 ([#152](https://github.com/0x676e67/wreq-util/pull/152))
- Merge pull request #140 from 0x676e67/feat/websocket-8-1403
- *(deps)* bump taiki-e/install-action from 2.87.20 to 2.90.11 ([#141](https://github.com/0x676e67/wreq-util/pull/141))
- *(ws)* use the public echo server in the HTTP/2 example
- *(deps)* update zstd requirement from 0.13.3 to 0.14.3 ([#130](https://github.com/0x676e67/wreq-util/pull/130))
- *(deps)* bump taiki-e/install-action from 2.85.5 to 2.87.20 ([#119](https://github.com/0x676e67/wreq-util/pull/119))
- *(deps)* bump taiki-e/install-action from 2 to 2.85.5 ([#106](https://github.com/0x676e67/wreq-util/pull/106))
- *(deps)* update brotli requirement from 8.0.2 to 9.0.0 ([#113](https://github.com/0x676e67/wreq-util/pull/113))
- Update README.md
- *(emulate)* port browser profiles and opt-in Chromium PKI ([#112](https://github.com/0x676e67/wreq-util/pull/112))
- Update .gitignore
- Rename release-plz.toml to .release-plz.toml
- Rename rustfmt.toml to .rustfmt.toml

### Added

- *(emulate)* Add Firefox 152 profile.

### Fixed

- *(emulate)* Fix Firefox 150 and 151 cipher suite lists.
- *(emulate)* Correct Firefox 147 and later `Accept-Language` q-value to `0.9`.
- *(emulate)* With `emulation-chromium-pki`, randomize Chrome 152/153 Trust Anchor ID order per native configuration and retain raw-byte sorted order for Chrome 154.

## [0.2.1](https://github.com/0x676e67/wreq-util/compare/v0.2.0...wreq-util-v0.2.1) - 2026-11-10

### Security

- Upgrade zstd to 0.14.3 to address the zstd and zstd-safe security advisories. This patch retains the 0.2.0 API.

## [0.2.0](https://github.com/0x676e67/wreq-util/compare/v0.1.0...v0.2.0) - 2026-08-22

### Fixed

- *(ci)* use default Cargo Dependabot strategy
- correct header order and add missing headers in emulation profiles ([#104](https://github.com/0x676e67/wreq-util/pull/104))

### Other

- *(release)* [**breaking**] reset version baseline ([#108](https://github.com/0x676e67/wreq-util/pull/108))
- Modify Dependabot settings for Cargo
- *(example)* Update URLs for emulation examples in emulate.rs
- Update API endpoint in README example

## [3.0.0-rc.14](https://github.com/0x676e67/wreq-util/compare/v3.0.0-rc.13...v3.0.0-rc.14) - 2026-07-04

### Fixed

- *(emulate)* Fix chrome accept header `q` value ([#101](https://github.com/0x676e67/wreq-util/pull/101))

### Other

- *(deps)* bump actions/checkout from 6 to 7 ([#100](https://github.com/0x676e67/wreq-util/pull/100))

## [3.0.0-rc.13](https://github.com/0x676e67/wreq-util/compare/v3.0.0-rc.12...v3.0.0-rc.13) - 2026-06-19

### Added

- add Emulation::weighted_random for traffic-weighted profile selection ([#97](https://github.com/0x676e67/wreq-util/pull/97))

### Other

- Add Chrome 149 to emulation profiles ([#99](https://github.com/0x676e67/wreq-util/pull/99))

## [3.0.0-rc.12](https://github.com/0x676e67/wreq-util/compare/v3.0.0-rc.11...v3.0.0-rc.12) - 2026-06-03

### Added

- *(emulate)* Add Firefox 150-151 ([#93](https://github.com/0x676e67/wreq-util/pull/93))
- *(emulate)* Add Chrome/Edge 148，Opera 131，Safari 26-2/4 ([#92](https://github.com/0x676e67/wreq-util/pull/92))
- *(emulate)* export enum variants ([#87](https://github.com/0x676e67/wreq-util/pull/87))
- *(emulation)* add Chrome and Edge 146-147 ([#86](https://github.com/0x676e67/wreq-util/pull/86))
- *(emulation)* add Opera 120-130 and Firefox 148-149 support ([#82](https://github.com/0x676e67/wreq-util/pull/82))

### Fixed

- *(emulate)* fix HTTP2 configuration for OkHttp ([#94](https://github.com/0x676e67/wreq-util/pull/94))
- fix build
- fix chrome grease value and brand order ([#91](https://github.com/0x676e67/wreq-util/pull/91))
- fix

### Other

- Update Cargo.toml
- Update Cargo.toml
- Update README.md
- fix docs build ([#95](https://github.com/0x676e67/wreq-util/pull/95))
- Update wreq and wreq-util versions in README
- release-plz.yml
- *(deps)* bump softprops/action-gh-release from 2 to 3 ([#89](https://github.com/0x676e67/wreq-util/pull/89))
- Add Discord chat badge to README
- Add rustfmt configuration settings
- Update issue submission instructions in README
- Update Cargo.toml
- Update copyright year and owner in LICENSE file
- Revise contributing section and add FAQ
- Update Apache-2.0
- export
- Update Cargo.toml
- update deps
- update
- *(macros)* fmt code ([#85](https://github.com/0x676e67/wreq-util/pull/85))
- *(macros)* fmt code
- Fix variable naming in emulate.rs
- *(emulation)* refine abstraction for emulation settings ([#84](https://github.com/0x676e67/wreq-util/pull/84))
- fmt
- Change 'Overview' header to 'Features'
- *(mod)* use `emulate` when applying `emulation` ([#83](https://github.com/0x676e67/wreq-util/pull/83))
- Update `Contributing` section in `README.md`  ([#81](https://github.com/0x676e67/wreq-util/pull/81))
