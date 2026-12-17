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
//!
//! ```
//! use status_codes::{ftp, http, nntp, rtsp, sip, smtp, websocket};
//!
//! assert_eq!(http::CONTINUE_100, 100);
//! assert!(http::is_success(http::OK_200));
//! assert_eq!(ftp::USER_LOGGED_IN_230, 230);
//! assert_eq!(smtp::START_MAIL_INPUT_354, 354);
//! assert_eq!(sip::BUSY_HERE_486, 486);
//! assert_eq!(rtsp::SESSION_NOT_FOUND_454, 454);
//! assert_eq!(nntp::ARTICLE_FOLLOWS_220, 220);
//! assert_eq!(websocket::NORMAL_CLOSURE_1000, 1000);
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
//! To add another protocol, see the [contributing guide](https://github.com/markodowd/status-codes/blob/main/CONTRIBUTING.md).

#![no_std]
#![forbid(unsafe_code)]

#[macro_use]
mod macros;

pub mod ftp;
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
