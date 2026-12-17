# status-codes

[![CI](https://github.com/markodowd/status-codes/actions/workflows/ci.yml/badge.svg)](https://github.com/markodowd/status-codes/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/status-codes.svg)](https://crates.io/crates/status-codes)
[![docs.rs](https://img.shields.io/docsrs/status-codes)](https://docs.rs/status-codes)

Descriptive status codes for common network protocols, so your code can say
`http::NOT_FOUND_404` instead of a bare `404`.

Inspired by the [Django REST framework `status` module](https://www.django-rest-framework.org/api-guide/status-codes/).
Each protocol has its own module, with:

- **Constants** for every code, named `DESCRIPTION_NUMBER` (e.g. `OK_200`), so
  both the meaning and the number are visible where the code is used.
- **Range checks** such as `http::is_success(code)`. They are `const fn`, so
  they also work at compile time.

The library has no dependencies, and every code is a plain `u16`, so it works
alongside any HTTP, mail or networking crate.

## Supported protocols

| Module | Protocol | Specification | Range checks |
|---|---|---|---|
| `http` | HTTP status codes | RFC 2616, RFC 6585, RFC 4918 | `is_informational`, `is_success`, `is_redirect`, `is_client_error`, `is_server_error` |
| `ftp` | FTP reply codes | RFC 959, RFC 2428 | `is_positive_preliminary`, `is_positive_completion`, `is_positive_intermediate`, `is_transient_negative`, `is_permanent_negative` |
| `smtp` | SMTP reply codes | RFC 5321, RFC 4954, RFC 7504 | Same as `ftp` |
| `sip` | SIP response codes | RFC 3261 and extensions | `is_provisional`, `is_success`, `is_redirect`, `is_client_error`, `is_server_error`, `is_global_failure` |
| `rtsp` | RTSP status codes | RFC 7826 (2.0), RFC 2326 (1.0) | Same as `http` |
| `nntp` | NNTP response codes | RFC 3977, RFC 4642–4644 | `is_informative`, `is_completed`, `is_continue`, `is_command_failed`, `is_command_error` |
| `websocket` | WebSocket close codes | RFC 6455 | `is_protocol_defined`, `is_registered`, `is_private_use`, `is_reserved` |

## Installation

```sh
cargo add status-codes
```

or add it to your `Cargo.toml`:

```toml
[dependencies]
status-codes = "0.1"
```

It uses the Rust 2024 edition, so it needs Rust 1.85 or later.

## Usage

### Constants

```rust
use status_codes::http;

assert_eq!(http::OK_200, 200);
assert_eq!(http::NOT_FOUND_404, 404);
assert_eq!(http::IM_A_TEAPOT_418, 418);
```

### Matching on a code

The constants can be used as `match` patterns:

```rust
use status_codes::http;

fn describe(code: u16) -> &'static str {
    match code {
        http::OK_200 => "all good",
        http::NOT_FOUND_404 => "no such page",
        http::TOO_MANY_REQUESTS_429 => "slow down",
        c if http::is_server_error(c) => "server problem",
        _ => "something else",
    }
}

assert_eq!(describe(404), "no such page");
assert_eq!(describe(503), "server problem");
```

### Range checks

```rust
use status_codes::http;

assert!(http::is_success(http::CREATED_201));
assert!(http::is_redirect(http::PERMANENT_REDIRECT_308));
assert!(http::is_client_error(http::UNAUTHORIZED_401));
assert!(!http::is_server_error(http::OK_200));

// They are `const fn`, so they also work in constants.
const RETRYABLE: bool = http::is_server_error(http::SERVICE_UNAVAILABLE_503);
assert!(RETRYABLE);
```

### Mail: deciding whether to retry an SMTP reply

The FTP and SMTP range checks follow those protocols' own meanings: 4xx is a
temporary failure, 5xx is a permanent one.

```rust
use status_codes::smtp;

fn should_retry(reply: u16) -> bool {
    smtp::is_transient_negative(reply)
}

assert!(should_retry(smtp::MAILBOX_BUSY_450));
assert!(!should_retry(smtp::MAILBOX_UNAVAILABLE_550));
assert!(smtp::is_positive_intermediate(smtp::START_MAIL_INPUT_354));
```

### FTP login flow

```rust
use status_codes::ftp;

fn after_user_command(reply: u16) -> &'static str {
    match reply {
        ftp::USER_LOGGED_IN_230 => "logged in",
        ftp::USER_NAME_OKAY_NEED_PASSWORD_331 => "send PASS",
        ftp::NOT_LOGGED_IN_530 => "login refused",
        _ => "unexpected reply",
    }
}

assert_eq!(after_user_command(331), "send PASS");
```

### SIP calls

```rust
use status_codes::sip;

assert!(sip::is_provisional(sip::RINGING_180));
assert!(sip::is_client_error(sip::BUSY_HERE_486));
assert!(sip::is_global_failure(sip::DECLINE_603));
```

### WebSocket close codes

Some close codes are reserved and must never be sent in a Close frame.
`is_reserved` lets you check before sending:

```rust
use status_codes::websocket;

assert!(!websocket::is_reserved(websocket::NORMAL_CLOSURE_1000));
assert!(websocket::is_reserved(websocket::ABNORMAL_CLOSURE_1006));

// 4000–4999 are free for applications to define.
const SESSION_EXPIRED: u16 = 4001;
assert!(websocket::is_private_use(SESSION_EXPIRED));
```

### Using several protocols together

```rust
use status_codes::{http, nntp, rtsp};

assert_eq!(rtsp::SESSION_NOT_FOUND_454, 454);
assert!(nntp::is_command_failed(nntp::NO_SUCH_NEWSGROUP_411));

// Codes are plain `u16`s, so the same number can mean different things in
// different protocols; the module name makes it clear which one you mean.
assert_eq!(http::MISDIRECTED_REQUEST_421, 421);
assert_eq!(nntp::NO_NEXT_ARTICLE_421, 421);
```

## Naming conventions

- **Modules** are lower-case protocol names: `http`, `smtp`, `websocket`.
- **Constants** are the description in `SCREAMING_SNAKE_CASE` followed by the
  number: `SERVICE_UNAVAILABLE_503`.
- **Range checks** use each protocol's own terms from its specification, for
  example `is_provisional` for SIP and `is_transient_negative` for SMTP.
- **Codes from a later RFC** than the protocol's main specification have a doc
  comment naming that RFC. Run `cargo doc --open` to browse them.

## Adding a protocol

1. Create `src/<protocol>.rs` with the constants and any range checks.
2. Add `pub mod <protocol>;` to `src/lib.rs`.

Its codes are then available as `status_codes::<protocol>::...`.

## Testing

```sh
cargo test
```

The examples in this README are compiled and run as part of the test suite.

## License

Licensed under the [MIT License](LICENSE).
