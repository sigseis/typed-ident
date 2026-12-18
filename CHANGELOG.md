# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

Versions `0.0.x` are considered early alpha. Breaking changes may occur in any
release during this time, including patch releases.

## [Unreleased]

## [0.0.6] - 2026-12-18

### Added

- Added a `Spanned` type to hold `Span` and rawness information for proc-macro idents.

### Breaking Changes

- Trait impl generic on `As*` and `To*` traits changed completely.
- Changed types on construction functions for `TypedIdent` (back to qualified types).
- Changed `ToTypedIdent` trait to be specific to proc-macro idents (it now returns a `Spanned<Ident>`).
- Removed the `AsTypedIdent` trait (no longer needed).
- Removed some functions from the `ToProcIdent` trait (no longer needed).
- Remove the `AsciiPunctuation` delimiter (no preset uses it).
- Remove the `first_segment` and `last_segment` functions on `Ident`.

## [0.0.5] - 2026-12-17

### Added

- Traits for dealing with specific generic situations; `AsTypedIdent`, `ToTypedIdent`, and `TypedIdent`.
- Added support for converting from/to `proc_macro2::Ident`, `proc_macro2::TokenTree`.
- Added support for typed identifiers to be quoted with `quote!` (using call-site span).
- Added functions for processing data without requiring validation (`typed_ident::str`).

### Breaking Changes

- Severely changed `Identifier` trait to only contain syntax configurations.

## [0.0.4] - 2026-11-11

### Added

- Added `Error` trait impl to `Error` and `SyntaxError` types.
- Added a new `serde` feature that enables `Deserialize` and `Serialize` on most types.

## [0.0.3] - 2026-10-16

### Added

- Added the ability to iterate over words of a fragment; `Words`, `StrWords`, `WordIndices`, `StrWordIndices`.
- Added `Owned*Segment` variant type aliases for presets.
- Added `TryFrom<String>` for owned types (such as `Box<Chunk>`, `Box<Fragment>`, and `Box<Ident>`).
- Loosened the argument requirements for `new` and `new_boxed`.

### Breaking Changes

- Changed `Fragment` to also return `Box<Fragment>` where appropriate (for consistency with `Ident`).
- Changed the result types for `To*` conversion traits to support various different result type bindings.
- Hid the `SliceIndex` type so that it cannot be named by the end-user.
- Removed `ConvertibleIdentifier` and `FormattableIdentifier`, now you can just use `Identifier`.
- Removed `UNICODE_*` constants other than `UNICODE_VERSION`, changed reported version calculation.
- Removed the `_opts` formatting variants from the `As*` and `To*` traits.
- Removed the `presets` feature flag (presets are now always enabled).
- Removed the plain-form formatter variants that were added in v0.0.2.
- Renamed `Chunk`'s `WordStrs` and `WordStrIndices` to `StrWords` and `StrWordIndices`.
- Renamed `into_owned` to `to_owned` to better match other similar methods/traits.
- The `alloc`, `core`, and `error` modules are now private, re-exporting their contents into their parents.

## [0.0.2] - 2026-09-18

### Added

- Added profile variants of `CasedCamelIdent`, `CasedHybridIdent`, `CasedKebabIdent`, `CasedSnakeIdent`.
- Added generated functions for titlecase and combining character mappings.
- Added plain-form formatter variants.

### Breaking Changes

- Removed `IdentBuf`.
- Changed existing `IdentBuf` usage to `FragmentBuf`.
- Removed `Ident` functions that returned `Option<&Ident>`.
- Removed or consolidated redundant `FragmentBuf` and `IdentBuf` function
  variants.

### Changed

- Updated and clarified the documentation.

## [0.0.1] - 2026-09-07

### Added

- Published the initial version of the crate.

[Unreleased]: https://github.com/sigseis/typed-ident/compare/v0.0.6...HEAD
[0.0.6]: https://github.com/sigseis/typed-ident/compare/v0.0.5...v0.0.6
[0.0.5]: https://github.com/sigseis/typed-ident/compare/v0.0.4...v0.0.5
[0.0.4]: https://github.com/sigseis/typed-ident/compare/v0.0.3...v0.0.4
[0.0.3]: https://github.com/sigseis/typed-ident/compare/v0.0.2...v0.0.3
[0.0.2]: https://github.com/sigseis/typed-ident/compare/v0.0.1...v0.0.2
[0.0.1]: https://github.com/sigseis/typed-ident/releases/tag/v0.0.1
