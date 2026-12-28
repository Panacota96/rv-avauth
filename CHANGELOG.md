# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses
[Semantic Versioning](https://semver.org/spec/v2.0.0.html). Entries are generated from
[Conventional Commits](https://www.conventionalcommits.org/) by release-please and reviewed by a human.

## [0.5.0](https://github.com/Panacota96/rv-avauth/compare/v0.4.0...v0.5.0) (2026-12-28)


### Features

* **gui:** name the findings on screen and never write into evidence ([#34](https://github.com/Panacota96/rv-avauth/issues/34)) ([f9767fe](https://github.com/Panacota96/rv-avauth/commit/f9767fe7125b46b8115b9d7d73d34d378eb8b90b))


### Bug Fixes

* check a case the same way in every tool ([#35](https://github.com/Panacota96/rv-avauth/issues/35)) ([598e784](https://github.com/Panacota96/rv-avauth/commit/598e784e71e21e21e75af10de9b9fcefbe6794cb))
* **gui:** end the audit log when the window closes during a run ([#30](https://github.com/Panacota96/rv-avauth/issues/30)) ([faab0e6](https://github.com/Panacota96/rv-avauth/commit/faab0e67aeec20cab0fd7c200147669b99336018))
* keep the review log and registered paths on the named folder ([#42](https://github.com/Panacota96/rv-avauth/issues/42)) ([e51112e](https://github.com/Panacota96/rv-avauth/commit/e51112e588a50120e65751da127d6f8942a41cc5))

## [0.4.0](https://github.com/Panacota96/rv-avauth/compare/v0.3.4...v0.4.0) (2026-12-23)


### Features

* **gui:** in-app How to use help (R-045) ([#25](https://github.com/Panacota96/rv-avauth/issues/25)) ([683084b](https://github.com/Panacota96/rv-avauth/commit/683084b52466c2d173384cfbb1777030a4a53df1))


### Bug Fixes

* **gui:** never show a run under another case ([#29](https://github.com/Panacota96/rv-avauth/issues/29)) ([c340f0a](https://github.com/Panacota96/rv-avauth/commit/c340f0a63a8870101606ce342d097f3f2d697805))
* report dead workers, skipped links and files dropped during a run ([#28](https://github.com/Panacota96/rv-avauth/issues/28)) ([0cdff15](https://github.com/Panacota96/rv-avauth/commit/0cdff158ac78d0a019ba9a6788d775f06e2dd9f3))

## [0.3.4](https://github.com/Panacota96/rv-avauth/compare/v0.3.3...v0.3.4) (2026-12-15)


### Bug Fixes

* **core:** compare log paths case-insensitively on Windows (R-047) ([#24](https://github.com/Panacota96/rv-avauth/issues/24)) ([92c1057](https://github.com/Panacota96/rv-avauth/commit/92c1057d888af96c2e5029c82b3906d086d4558e))
* **gui:** open links in the browser ([#22](https://github.com/Panacota96/rv-avauth/issues/22)) ([829e20e](https://github.com/Panacota96/rv-avauth/commit/829e20e5d17b1458292401c8810814dcbfa8f695))

## [0.3.3](https://github.com/Panacota96/rv-avauth/compare/v0.3.2...v0.3.3) (2026-12-08)


### Bug Fixes

* **deps:** bump serde_json to 1.0.157 for RUSTSEC-2026-0649/0650 (R-036) ([#20](https://github.com/Panacota96/rv-avauth/issues/20)) ([c4a3ca1](https://github.com/Panacota96/rv-avauth/commit/c4a3ca15185fb022c05f4cc0bce645fb756fe9fc))
* **deps:** bump yanked pin-project-lite 0.2.17 to 0.2.19 (R-034) ([#18](https://github.com/Panacota96/rv-avauth/issues/18)) ([938bdc1](https://github.com/Panacota96/rv-avauth/commit/938bdc1adc608a654cae33c5826b12ad1a7c8fae))

## [0.3.2](https://github.com/Panacota96/rv-avauth/compare/v0.3.1...v0.3.2) (2026-11-25)


### Bug Fixes

* **trust:** accept leap seconds only at 23:59:60; test imprint and nonce bounds ([#15](https://github.com/Panacota96/rv-avauth/issues/15)) ([a6c0c51](https://github.com/Panacota96/rv-avauth/commit/a6c0c5181d43059854561f5157555a5e3b907efc))
* **trust:** reject malformed timestamp times instead of panicking; require the nonce ([#12](https://github.com/Panacota96/rv-avauth/issues/12)) ([f9c9063](https://github.com/Panacota96/rv-avauth/commit/f9c9063fea5d10a41a5a14f46acb4b020e5f121f))

## [0.3.1](https://github.com/Panacota96/rv-avauth/compare/v0.3.0...v0.3.1) (2026-11-24)


### Performance Improvements

* **verify:** stream the audit log instead of holding every entry ([#10](https://github.com/Panacota96/rv-avauth/issues/10)) ([027cc57](https://github.com/Panacota96/rv-avauth/commit/027cc570becd3f19ac076547713fc5d6d1fe1763))

## [0.3.0](https://github.com/Panacota96/rv-avauth/compare/v0.2.0...v0.3.0) (2026-11-21)


### Features

* **update:** check for a newer release (update-check, start-up banner) ([#8](https://github.com/Panacota96/rv-avauth/issues/8)) ([0015ad9](https://github.com/Panacota96/rv-avauth/commit/0015ad99e4b7d0a37b46ba3f2f90469c235f38af))

## [0.2.0](https://github.com/Panacota96/rv-avauth/compare/v0.1.0...v0.2.0) (2026-11-19)


### Features

* RV AvAuth v0.1 — audio and video authenticity signals ([#7](https://github.com/Panacota96/rv-avauth/issues/7)) ([4363dc3](https://github.com/Panacota96/rv-avauth/commit/4363dc313c15a636ea88fb3a9c032192f54ce962))


### Bug Fixes

* **core:** late audit entries and redirected run folders cannot hide an edited output ([978ee31](https://github.com/Panacota96/rv-avauth/commit/978ee31da94e5c6c5327d86c47af281102c026a2))
* **core:** re-hash the outputs a run's audit log records in verify-log and verify-case ([b30348c](https://github.com/Panacota96/rv-avauth/commit/b30348c95cf8deab43aebdedbdee04a27875bfdb))
* verify-log and verify-case re-hash the outputs the audit log records ([4405cc3](https://github.com/Panacota96/rv-avauth/commit/4405cc310c2d1d5f5d0f91f4fa3a1cee11f3279d))

## [Unreleased]

### Added
- Project scaffolded with rakvor-tool-forge (rust profile) on 2026-11-11.
- `analyze` command (`scan` kept as a hidden alias): audio and video authenticity signals for MP4/MOV/M4A/3GP,
  WAV (RIFF/RF64), Ogg (Opus/Vorbis) and MP3, with 37 media findings (structure, encoder traces, times,
  durations, metadata), each worded in EN/ES/FR with what it shows and what it does not prove.
- `rv-avauth-media` crate: bounded pure-Rust parsers (`#![forbid(unsafe_code)]`), encoder classification,
  signals and the structural reference fingerprint; hostile-input and byte-mutation tests.
- Worker-process isolation per media file (`--worker-timeout`, `--worker-memory`), second-read re-hash
  (`EVIDENCE_CHANGED_DURING_ANALYSIS`), `PARSER_FAILED` on crash, hang or memory limit.
- `--reference FILE`: comparison of 11 structural aspects with a file from the claimed device or app.
- Per-item `structure.json`, `metadata.json`, `reference-comparison.json`, hashed and audited; media section in
  the technical HTML/PDF/JSON reports.
- GUI: section 5 (reference file, time limit per file, audited `ui_reference_changed`,
  `ui_worker_timeout_changed`) and a per-file result list; headless screenshot example.
- Synthetic samples generated by `tests/make_samples.py` with `expected_findings.json` as ground truth.
- ADR 0002: v0.1 scope and assumptions.
