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
- **Range checks** such as `http::is_success(code)`.
- **Reason phrases**: `http::reason_phrase(404)` returns `Some("Not Found")`.
- **A list of every code**: `http::CODES`, in ascending order.

Codes are plain `u16` numbers by default, and you convert one to text only
when you need it. All functions are `const fn`, so they also work at compile
time.

The library has no dependencies, and every code is a plain `u16`, so it works
alongside any HTTP, mail or networking crate. It is `#![no_std]` and needs no
allocator, so it also works in embedded and other environments without the
Rust standard library, and it contains no `unsafe` code
(`#![forbid(unsafe_code)]`).

## Supported protocols

| Module | Protocol | Specification | Range checks |
|---|---|---|---|
| `http` | HTTP status codes | RFC 9110 and extensions | `is_informational`, `is_success`, `is_redirect`, `is_client_error`, `is_server_error` |
| `ftp` | FTP reply codes | RFC 959, RFC 2428, RFC 2228 | `is_positive_preliminary`, `is_positive_completion`, `is_positive_intermediate`, `is_transient_negative`, `is_permanent_negative`, `is_protected` |
| `smtp` | SMTP reply codes | RFC 5321, RFC 4954, RFC 7504, RFC 3207 | Same as `ftp`, except `is_protected` |
| `sip` | SIP response codes | RFC 3261 and extensions | `is_provisional`, `is_success`, `is_redirect`, `is_client_error`, `is_server_error`, `is_global_failure` |
| `rtsp` | RTSP status codes | RFC 7826 (2.0), RFC 2326 (1.0) | Same as `http` |
| `nntp` | NNTP response codes | RFC 3977, RFC 4642–4644, RFC 8054 | `is_informative`, `is_completed`, `is_continue`, `is_command_failed`, `is_command_error` |
| `websocket` | WebSocket close codes | RFC 6455 | `is_protocol_defined`, `is_registered`, `is_private_use`, `is_reserved` |
| `grpc` | gRPC status codes | gRPC status codes, `google.rpc.Code` | None: gRPC codes have no ranges |

Every module also has a `reason_phrase(code)` function that returns the
code's text, and a `CODES` list of every code it defines.

## Installation

```sh
cargo add status-codes
```

or add it to your `Cargo.toml`:

```toml
[dependencies]
status-codes = "0.2"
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

### Converting a code to text

Each module's `reason_phrase` function returns the text for a code, or `None`
if the module doesn't define that code:

```rust
use status_codes::http;

assert_eq!(http::reason_phrase(http::NOT_FOUND_404), Some("Not Found"));
assert_eq!(http::reason_phrase(http::IM_A_TEAPOT_418), Some("I'm a teapot"));
assert_eq!(http::reason_phrase(299), None);

// Build a status line such as "404 Not Found".
let code = http::NOT_FOUND_404;
let line = format!("{code} {}", http::reason_phrase(code).unwrap_or("Unknown"));
assert_eq!(line, "404 Not Found");

// For just the number as a string, use `to_string`.
assert_eq!(code.to_string(), "404");
```

The same number can have different text in different protocols:

```rust
use status_codes::{http, sip};

assert_eq!(http::reason_phrase(302), Some("Found"));
assert_eq!(sip::reason_phrase(302), Some("Moved Temporarily"));
```

HTTP, SIP, RTSP and WebSocket phrases follow the names in their
specifications. FTP, SMTP and NNTP servers send their own free-form text with
each reply, so the phrases for those modules are short descriptions of each
code's meaning rather than text you will see on the wire.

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

// Describe the reply in a log message.
let reply = smtp::MAILBOX_UNAVAILABLE_550;
let message = format!(
    "delivery failed: {reply} {}",
    smtp::reason_phrase(reply).unwrap_or("Unknown Reply"),
);
assert_eq!(message, "delivery failed: 550 Mailbox Unavailable");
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

// Show the caller why the call didn't connect.
assert_eq!(sip::reason_phrase(sip::BUSY_HERE_486), Some("Busy Here"));
```

### WebSocket close codes

Some close codes are reserved and must never be sent in a Close frame.
`is_reserved` lets you check before sending:

```rust
use status_codes::websocket;

assert!(!websocket::is_reserved(websocket::NORMAL_CLOSURE_1000));
assert!(websocket::is_reserved(websocket::ABNORMAL_CLOSURE_1006));

// Text for a close code received from the other side.
assert_eq!(
    websocket::reason_phrase(websocket::GOING_AWAY_1001),
    Some("Going Away"),
);

// 3000–3999 are registered with IANA for libraries and frameworks.
assert!(websocket::is_registered(websocket::UNAUTHORIZED_3000));

// 4000–4999 are free for applications to define.
const SESSION_EXPIRED: u16 = 4001;
assert!(websocket::is_private_use(SESSION_EXPIRED));

// Codes the crate doesn't define, such as your own, have no phrase.
assert_eq!(websocket::reason_phrase(SESSION_EXPIRED), None);
```

### gRPC status codes

gRPC codes are a fixed list from 0 to 16. gRPC libraries usually use `i32`,
so convert with `i32::from`:

```rust
use status_codes::grpc;

fn should_retry(status: i32) -> bool {
    status == i32::from(grpc::UNAVAILABLE_14)
}

assert!(should_retry(14));
assert_eq!(grpc::reason_phrase(grpc::DEADLINE_EXCEEDED_4), Some("Deadline Exceeded"));
```

### Listing every code

Each module's `CODES` lists every code it defines, in ascending order:

```rust
use status_codes::http;

assert_eq!(http::CODES.first(), Some(&100));
assert!(http::CODES.contains(&http::IM_A_TEAPOT_418));

// Every code in the list has a reason phrase.
for &code in http::CODES {
    assert!(http::reason_phrase(code).is_some());
}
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

assert_eq!(http::reason_phrase(421), Some("Misdirected Request"));
assert_eq!(nntp::reason_phrase(421), Some("No Next Article"));
```

## Naming conventions

- **Modules** are lower-case protocol names: `http`, `smtp`, `websocket`.
- **Constants** are the description in `SCREAMING_SNAKE_CASE` followed by the
  number: `SERVICE_UNAVAILABLE_503`.
- **Range checks** use each protocol's own terms from its specification, for
  example `is_provisional` for SIP and `is_transient_negative` for SMTP.
- **Reason phrases** come from `reason_phrase(code)` in every module and use
  Title Case, except where a specification spells a phrase differently (for
  example HTTP's `I'm a teapot`).
- **Codes from a later RFC** than the protocol's main specification have a doc
  comment naming that RFC. Run `cargo doc --open` to browse them.

## Contributing

Contributions are welcome, including corrections and new protocols. See
[CONTRIBUTING.md](CONTRIBUTING.md) for the development setup and a
step-by-step guide to adding a protocol.

## Testing

```sh
cargo test
```

The examples in this README are compiled and run as part of the test suite.

## Changelog

See [CHANGELOG.md](CHANGELOG.md) for the changes in each release.

## License

Licensed under the [MIT License](LICENSE).
