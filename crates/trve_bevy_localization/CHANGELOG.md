# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.1](https://github.com/TrveSoft/trve_bevy/compare/trve_bevy_localization-v0.4.0...trve_bevy_localization-v0.4.1) - 2026-12-12

### Added

- *(trve_bevy_localization)* Adds LocalizedNamePlugin

### Other

- *(trve_bevy_localization)* Update README.md

## [0.4.0](https://github.com/TrveSoft/trve_bevy/compare/trve_bevy_localization-v0.3.1...trve_bevy_localization-v0.4.0) - 2026-11-09

### Added

- _(dependencies)_ [**breaking**] Update bevy to 0.20

## [0.3.1](https://github.com/TrveSoft/trve_bevy/compare/trve_bevy_localization-v0.3.0...trve_bevy_localization-v0.3.1) - 2026-07-17

### Fixed

- _(localization)_ Fixes LocalizedText2d not properly updating

## [0.3.0](https://github.com/TrveSoft/trve_bevy/compare/trve_bevy_localization-v0.2.1...trve_bevy_localization-v0.3.0) - 2026-07-14

### Added

- _(crate)_ [**breaking**] Remove reflect feature
- _(crate)_ [**breaking**] Feature gate text components
- _(localization)_ Add Text2d support
- _(localization)_ Run LocalizedText update systems only if component exists
- _(localization)_ Add TextSpan support
- _(localization)_ Improve LocalizationManager logging

### Other

- Remove unnecessary import in trve_bevy_localization

## [0.2.1](https://github.com/TrveSoft/trve_bevy/compare/trve_bevy_localization-v0.2.0...trve_bevy_localization-v0.2.1) - 2026-07-01

### Added

- _(localization)_ Derive Default and Clone for LocalizedText

### Other

- Update trve_bevy_localization changelog formatting

## [0.2.0](https://github.com/TrveSoft/trve_bevy/compare/trve_bevy_localization-v0.1.1...trve_bevy_localization-v0.2.0) - 2026-06-23

### Added

- _(crate)_ [**breaking**] Update to bevy 0.19

### Other

- Add README.md

## [0.1.1](https://github.com/TrveSoft/trve_bevy/compare/trve_bevy_localization-v0.1.0...trve_bevy_localization-v0.1.1) - 2026-04-06

### Added

- _(localization)_ Add LocalizationManager::current_locale_string()
- _(localization)_ Add LocalizedText

## [0.1.0](https://github.com/TrveSoft/trve_bevy/releases/tag/trve_bevy_localization-v0.1.0) - 2026-03-26

### Added

- _(localization)_ Add LocalizationPlugin
