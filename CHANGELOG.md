# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-12-17

### Added

- `grpc` module with the 17 gRPC status codes (`OK_0` to `UNAUTHENTICATED_16`),
  each documented with its meaning from the gRPC specification.
- `CODES` in every module: a list of every code the module defines, in
  ascending order.
- Tests that, for every module, `CODES` is in ascending order, `reason_phrase`
  covers exactly the codes in `CODES`, and each code is in exactly one of the
  module's ranges.

## [0.2.4] - 2026-12-17

### Added

- The FTP security extension reply codes from RFC 2228, used by FTPS
  (RFC 4217): `ftp::USER_LOGGED_IN_AUTHORIZED_232`,
  `SECURITY_DATA_EXCHANGE_COMPLETE_234`, `SECURITY_DATA_EXCHANGE_SUCCESSFUL_235`,
  `SECURITY_MECHANISM_OK_334`, `SECURITY_DATA_ACCEPTABLE_335`,
  `USER_NAME_OKAY_NEED_PASSWORD_CHALLENGE_336`,
  `NEED_UNAVAILABLE_SECURITY_RESOURCE_431`, `COMMAND_PROTECTION_LEVEL_DENIED_533`,
  `REQUEST_DENIED_FOR_POLICY_REASONS_534`, `FAILED_SECURITY_CHECK_535`,
  `PROT_LEVEL_NOT_SUPPORTED_536`, `COMMAND_PROTECTION_LEVEL_NOT_SUPPORTED_537`,
  and the protected replies `INTEGRITY_PROTECTED_REPLY_631`,
  `CONFIDENTIALITY_AND_INTEGRITY_PROTECTED_REPLY_632` and
  `CONFIDENTIALITY_PROTECTED_REPLY_633`.
- `ftp::is_protected`, a range check for the 6xx protected replies.

### Changed

- `smtp::reason_phrase(538)` now returns "Encryption Required For Requested
  Authentication Mechanism" instead of "Encryption Required", matching
  RFC 4954: encryption is required for the chosen authentication mechanism,
  not for mail in general.

### Fixed

- Documented the STARTTLS meanings that RFC 3207 gives SMTP 454 ("TLS not
  available due to temporary reason") and 530 ("Must issue a STARTTLS command
  first").

## [0.2.3] - 2026-12-17

### Added

- `websocket::UNAUTHORIZED_3000`, `websocket::FORBIDDEN_3003` and
  `websocket::TIMEOUT_3008`, the general-purpose close codes registered with
  IANA in the 3000–3999 range.

### Changed

- `websocket` documentation explains that reason phrases write out the IANA
  registry's abbreviated names in full, and notes the registry's names for
  1005 and 1010 and the meaning of 1014.

## [0.2.2] - 2026-12-17

### Added

- `nntp::COMPRESSION_ACTIVE_206` (RFC 8054) and
  `nntp::CANNOT_INITIATE_TLS_580` (RFC 4642).

### Fixed

- `rtsp` reason phrases for 456 and 472 now match RFC 7826's capitalisation:
  "Header Field Not Valid for Resource" and "Failure to Establish Secure
  Connection".
- Documented that RTSP 463 means "Key Management Failure" in RTSP 1.0, and
  that NNTP 502 also means "command not permitted" after most commands.

## [0.2.1] - 2026-12-17

### Added

- The crate is now `#![no_std]`, so it can be used in embedded and other
  environments without the Rust standard library. It needs no allocator
  either. CI checks this by building for `thumbv6m-none-eabi`.
- `#![forbid(unsafe_code)]`, so the compiler guarantees the crate contains no
  `unsafe` code.

### Changed

- The package published to crates.io now contains only the source code,
  README, CHANGELOG and license, leaving out repository files such as the
  GitHub templates and CI workflow.

## [0.2.0] - 2026-12-17

### Changed

- `http` reason phrases now follow RFC 9110, the current HTTP specification:

  | Code | Old phrase | New phrase |
  |---|---|---|
  | 306 | Reserved | Unused |
  | 413 | Request Entity Too Large | Content Too Large |
  | 414 | Request-URI Too Long | URI Too Long |
  | 416 | Requested Range Not Satisfiable | Range Not Satisfiable |
  | 422 | Unprocessable Entity | Unprocessable Content |

  Code that compares `reason_phrase` results against the old text needs
  updating.
- The `http` module documentation now cites RFC 9110 instead of RFC 2616, and
  codes from other RFCs name their source.
- The crate description mentions reason phrases.

### Added

- `http` constants with the RFC 9110 names: `UNUSED_306`,
  `CONTENT_TOO_LARGE_413`, `URI_TOO_LONG_414`, `RANGE_NOT_SATISFIABLE_416` and
  `UNPROCESSABLE_CONTENT_422`.

### Deprecated

- The old `http` names `RESERVED_306`, `REQUEST_ENTITY_TOO_LARGE_413`,
  `REQUEST_URI_TOO_LONG_414`, `REQUESTED_RANGE_NOT_SATISFIABLE_416` and
  `UNPROCESSABLE_ENTITY_422`. They keep their values and still compile, with a
  warning pointing to the new name.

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

[Unreleased]: https://github.com/markodowd/status-codes/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/markodowd/status-codes/compare/v0.2.4...v0.3.0
[0.2.4]: https://github.com/markodowd/status-codes/compare/v0.2.3...v0.2.4
[0.2.3]: https://github.com/markodowd/status-codes/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/markodowd/status-codes/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/markodowd/status-codes/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/markodowd/status-codes/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/markodowd/status-codes/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/markodowd/status-codes/releases/tag/v0.1.0
