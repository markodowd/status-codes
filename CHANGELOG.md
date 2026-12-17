# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.1] - 2026-12-17

### Added

- `reason_phrase(code)` in every protocol module, returning the text for a
  code (e.g. `http::reason_phrase(404)` returns `Some("Not Found")`), or
  `None` for codes the module doesn't define. It is a `const fn`.
- Each constant's documentation now starts with its number and reason phrase.
- README section "Converting a code to text", and `reason_phrase` examples in
  the existing README examples.

### Changed

- Constants and reason phrases are now generated from a single list per
  module, so every code has a phrase. Constant names and values are
  unchanged.

## [0.1.0] - 2026-12-17

Initial release.

### Added

- Status code constants as plain `u16` values, named `DESCRIPTION_NUMBER`
  (e.g. `OK_200`), for seven protocols:
  - `http`: HTTP status codes (RFC 2616, RFC 6585, RFC 4918)
  - `ftp`: FTP reply codes (RFC 959, RFC 2428)
  - `smtp`: SMTP reply codes (RFC 5321, RFC 4954, RFC 7504)
  - `sip`: SIP response codes (RFC 3261 and extensions)
  - `rtsp`: RTSP status codes (RFC 7826, RFC 2326)
  - `nntp`: NNTP response codes (RFC 3977, RFC 4642–4644)
  - `websocket`: WebSocket close codes (RFC 6455)
- Range checks for each protocol, named after its specification's own terms,
  e.g. `http::is_success`, `smtp::is_transient_negative`,
  `sip::is_global_failure` and `websocket::is_reserved`. All are `const fn`.
- README with usage examples, which run as part of the test suite.
- MIT license.

[Unreleased]: https://github.com/markodowd/status-codes/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/markodowd/status-codes/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/markodowd/status-codes/releases/tag/v0.1.0
