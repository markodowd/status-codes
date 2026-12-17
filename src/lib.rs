//! Descriptive status codes, grouped by protocol.
//!
//! Each protocol lives in its own module:
//!
//! - [`http`] - HTTP status codes
//! - [`ftp`] - FTP reply codes
//! - [`smtp`] - SMTP reply codes
//! - [`sip`] - SIP response codes
//! - [`rtsp`] - RTSP status codes
//! - [`nntp`] - NNTP response codes
//! - [`websocket`] - WebSocket close codes
//! - [`grpc`] - gRPC status codes
//!
//! ```
//! use status_codes::{ftp, grpc, http, nntp, rtsp, sip, smtp, websocket};
//!
//! assert_eq!(http::CONTINUE_100, 100);
//! assert!(http::is_success(http::OK_200));
//! assert_eq!(ftp::USER_LOGGED_IN_230, 230);
//! assert_eq!(smtp::START_MAIL_INPUT_354, 354);
//! assert_eq!(sip::BUSY_HERE_486, 486);
//! assert_eq!(rtsp::SESSION_NOT_FOUND_454, 454);
//! assert_eq!(nntp::ARTICLE_FOLLOWS_220, 220);
//! assert_eq!(websocket::NORMAL_CLOSURE_1000, 1000);
//! assert_eq!(grpc::NOT_FOUND_5, 5);
//! ```
//!
//! Every module also has a `reason_phrase` function that turns a code into
//! its text, returning `None` for codes the module doesn't define:
//!
//! ```
//! use status_codes::{http, smtp};
//!
//! assert_eq!(http::reason_phrase(http::NOT_FOUND_404), Some("Not Found"));
//! assert_eq!(smtp::reason_phrase(250), Some("OK"));
//! assert_eq!(http::reason_phrase(299), None);
//! ```
//!
//! and a `CODES` list of every code it defines, in ascending order:
//!
//! ```
//! use status_codes::grpc;
//!
//! assert_eq!(grpc::CODES.len(), 17);
//! for &code in grpc::CODES {
//!     assert!(grpc::reason_phrase(code).is_some());
//! }
//! ```
//!
//! To add another protocol, see the [contributing guide](https://github.com/markodowd/status-codes/blob/main/CONTRIBUTING.md).

#![no_std]
#![forbid(unsafe_code)]

#[macro_use]
mod macros;

pub mod ftp;
pub mod grpc;
pub mod http;
pub mod nntp;
pub mod rtsp;
pub mod sip;
pub mod smtp;
pub mod websocket;

mod reply;

/// Compiles and runs the examples in `README.md` as doc tests.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks one module: `codes` is ascending with no duplicates,
    /// `reason_phrase` covers exactly those codes, and each code is in exactly
    /// one of `ranges` (if the module has range checks).
    fn check(
        codes: &[u16],
        reason_phrase: fn(u16) -> Option<&'static str>,
        ranges: &[fn(u16) -> bool],
    ) {
        assert!(!codes.is_empty());
        for pair in codes.windows(2) {
            assert!(
                pair[0] < pair[1],
                "{} is listed before {}",
                pair[0],
                pair[1]
            );
        }
        for code in 0..=u16::MAX {
            assert_eq!(
                reason_phrase(code).is_some(),
                codes.binary_search(&code).is_ok(),
                "CODES and reason_phrase disagree about {code}"
            );
        }
        if !ranges.is_empty() {
            for &code in codes {
                let matches = ranges.iter().filter(|in_range| in_range(code)).count();
                assert_eq!(matches, 1, "{code} is in {matches} ranges, not 1");
            }
        }
    }

    #[test]
    fn ftp() {
        use ftp::*;
        let ranges: &[fn(u16) -> bool] = &[
            is_positive_preliminary,
            is_positive_completion,
            is_positive_intermediate,
            is_transient_negative,
            is_permanent_negative,
            is_protected,
        ];
        check(CODES, reason_phrase, ranges);
    }

    #[test]
    fn grpc() {
        check(grpc::CODES, grpc::reason_phrase, &[]);
    }

    #[test]
    fn http() {
        use http::*;
        let ranges: &[fn(u16) -> bool] = &[
            is_informational,
            is_success,
            is_redirect,
            is_client_error,
            is_server_error,
        ];
        check(CODES, reason_phrase, ranges);
    }

    #[test]
    fn nntp() {
        use nntp::*;
        let ranges: &[fn(u16) -> bool] = &[
            is_informative,
            is_completed,
            is_continue,
            is_command_failed,
            is_command_error,
        ];
        check(CODES, reason_phrase, ranges);
    }

    #[test]
    fn rtsp() {
        use rtsp::*;
        let ranges: &[fn(u16) -> bool] = &[
            is_informational,
            is_success,
            is_redirect,
            is_client_error,
            is_server_error,
        ];
        check(CODES, reason_phrase, ranges);
    }

    #[test]
    fn sip() {
        use sip::*;
        let ranges: &[fn(u16) -> bool] = &[
            is_provisional,
            is_success,
            is_redirect,
            is_client_error,
            is_server_error,
            is_global_failure,
        ];
        check(CODES, reason_phrase, ranges);
    }

    #[test]
    fn smtp() {
        use smtp::*;
        let ranges: &[fn(u16) -> bool] = &[
            is_positive_preliminary,
            is_positive_completion,
            is_positive_intermediate,
            is_transient_negative,
            is_permanent_negative,
        ];
        check(CODES, reason_phrase, ranges);
    }

    #[test]
    fn websocket() {
        use websocket::*;
        let ranges: &[fn(u16) -> bool] = &[is_protocol_defined, is_registered, is_private_use];
        check(CODES, reason_phrase, ranges);
    }
}
