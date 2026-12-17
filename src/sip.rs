//! Descriptive SIP response codes, for code readability.
//!
//! Codes come from RFC 3261 unless a doc comment names a later RFC.
//!
//! See:
//! - RFC 3261 - <https://www.rfc-editor.org/rfc/rfc3261#section-21>
//! - IANA registry - <https://www.iana.org/assignments/sip-parameters>
//!
//! ```
//! use status_codes::sip;
//!
//! assert_eq!(sip::RINGING_180, 180);
//! assert!(sip::is_global_failure(sip::DECLINE_603));
//! ```

/// Returns `true` if `code` is in the 1xx (provisional) range.
pub const fn is_provisional(code: u16) -> bool {
    code >= 100 && code <= 199
}

/// Returns `true` if `code` is in the 2xx (success) range.
pub const fn is_success(code: u16) -> bool {
    code >= 200 && code <= 299
}

/// Returns `true` if `code` is in the 3xx (redirection) range.
pub const fn is_redirect(code: u16) -> bool {
    code >= 300 && code <= 399
}

/// Returns `true` if `code` is in the 4xx (client error) range.
pub const fn is_client_error(code: u16) -> bool {
    code >= 400 && code <= 499
}

/// Returns `true` if `code` is in the 5xx (server error) range.
pub const fn is_server_error(code: u16) -> bool {
    code >= 500 && code <= 599
}

/// Returns `true` if `code` is in the 6xx (global failure) range.
pub const fn is_global_failure(code: u16) -> bool {
    code >= 600 && code <= 699
}

// 1xx Provisional
pub const TRYING_100: u16 = 100;
pub const RINGING_180: u16 = 180;
pub const CALL_IS_BEING_FORWARDED_181: u16 = 181;
pub const QUEUED_182: u16 = 182;
pub const SESSION_PROGRESS_183: u16 = 183;
/// RFC 6228.
pub const EARLY_DIALOG_TERMINATED_199: u16 = 199;

// 2xx Success
pub const OK_200: u16 = 200;
/// RFC 3265 (deprecated by RFC 6665).
pub const ACCEPTED_202: u16 = 202;
/// RFC 5839.
pub const NO_NOTIFICATION_204: u16 = 204;

// 3xx Redirection
pub const MULTIPLE_CHOICES_300: u16 = 300;
pub const MOVED_PERMANENTLY_301: u16 = 301;
pub const MOVED_TEMPORARILY_302: u16 = 302;
pub const USE_PROXY_305: u16 = 305;
pub const ALTERNATIVE_SERVICE_380: u16 = 380;

// 4xx Client Error
pub const BAD_REQUEST_400: u16 = 400;
pub const UNAUTHORIZED_401: u16 = 401;
pub const PAYMENT_REQUIRED_402: u16 = 402;
pub const FORBIDDEN_403: u16 = 403;
pub const NOT_FOUND_404: u16 = 404;
pub const METHOD_NOT_ALLOWED_405: u16 = 405;
pub const NOT_ACCEPTABLE_406: u16 = 406;
pub const PROXY_AUTHENTICATION_REQUIRED_407: u16 = 407;
pub const REQUEST_TIMEOUT_408: u16 = 408;
pub const GONE_410: u16 = 410;
/// RFC 3903.
pub const CONDITIONAL_REQUEST_FAILED_412: u16 = 412;
pub const REQUEST_ENTITY_TOO_LARGE_413: u16 = 413;
pub const REQUEST_URI_TOO_LONG_414: u16 = 414;
pub const UNSUPPORTED_MEDIA_TYPE_415: u16 = 415;
pub const UNSUPPORTED_URI_SCHEME_416: u16 = 416;
/// RFC 4412.
pub const UNKNOWN_RESOURCE_PRIORITY_417: u16 = 417;
pub const BAD_EXTENSION_420: u16 = 420;
pub const EXTENSION_REQUIRED_421: u16 = 421;
/// RFC 4028.
pub const SESSION_INTERVAL_TOO_SMALL_422: u16 = 422;
pub const INTERVAL_TOO_BRIEF_423: u16 = 423;
/// RFC 6442.
pub const BAD_LOCATION_INFORMATION_424: u16 = 424;
/// RFC 8876.
pub const BAD_ALERT_MESSAGE_425: u16 = 425;
/// RFC 8224.
pub const USE_IDENTITY_HEADER_428: u16 = 428;
/// RFC 3892.
pub const PROVIDE_REFERRER_IDENTITY_429: u16 = 429;
/// RFC 5626.
pub const FLOW_FAILED_430: u16 = 430;
/// RFC 5079.
pub const ANONYMITY_DISALLOWED_433: u16 = 433;
/// RFC 8224.
pub const BAD_IDENTITY_INFO_436: u16 = 436;
/// RFC 8224.
pub const UNSUPPORTED_CREDENTIAL_437: u16 = 437;
/// RFC 8224.
pub const INVALID_IDENTITY_HEADER_438: u16 = 438;
/// RFC 5626.
pub const FIRST_HOP_LACKS_OUTBOUND_SUPPORT_439: u16 = 439;
/// RFC 5393.
pub const MAX_BREADTH_EXCEEDED_440: u16 = 440;
/// RFC 6086.
pub const BAD_INFO_PACKAGE_469: u16 = 469;
/// RFC 5360.
pub const CONSENT_NEEDED_470: u16 = 470;
pub const TEMPORARILY_UNAVAILABLE_480: u16 = 480;
pub const CALL_TRANSACTION_DOES_NOT_EXIST_481: u16 = 481;
pub const LOOP_DETECTED_482: u16 = 482;
pub const TOO_MANY_HOPS_483: u16 = 483;
pub const ADDRESS_INCOMPLETE_484: u16 = 484;
pub const AMBIGUOUS_485: u16 = 485;
pub const BUSY_HERE_486: u16 = 486;
pub const REQUEST_TERMINATED_487: u16 = 487;
pub const NOT_ACCEPTABLE_HERE_488: u16 = 488;
/// RFC 6665.
pub const BAD_EVENT_489: u16 = 489;
pub const REQUEST_PENDING_491: u16 = 491;
pub const UNDECIPHERABLE_493: u16 = 493;
/// RFC 3329.
pub const SECURITY_AGREEMENT_REQUIRED_494: u16 = 494;

// 5xx Server Error
pub const SERVER_INTERNAL_ERROR_500: u16 = 500;
pub const NOT_IMPLEMENTED_501: u16 = 501;
pub const BAD_GATEWAY_502: u16 = 502;
pub const SERVICE_UNAVAILABLE_503: u16 = 503;
pub const SERVER_TIMEOUT_504: u16 = 504;
pub const VERSION_NOT_SUPPORTED_505: u16 = 505;
pub const MESSAGE_TOO_LARGE_513: u16 = 513;
/// RFC 8599.
pub const PUSH_NOTIFICATION_SERVICE_NOT_SUPPORTED_555: u16 = 555;
/// RFC 3312.
pub const PRECONDITION_FAILURE_580: u16 = 580;

// 6xx Global Failure
pub const BUSY_EVERYWHERE_600: u16 = 600;
pub const DECLINE_603: u16 = 603;
pub const DOES_NOT_EXIST_ANYWHERE_604: u16 = 604;
pub const NOT_ACCEPTABLE_606: u16 = 606;
/// RFC 8197.
pub const UNWANTED_607: u16 = 607;
/// RFC 8688.
pub const REJECTED_608: u16 = 608;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(TRYING_100, 100);
        assert_eq!(BUSY_HERE_486, 486);
        assert_eq!(REJECTED_608, 608);
    }

    #[test]
    fn classes() {
        assert!(is_provisional(RINGING_180));
        assert!(is_success(OK_200));
        assert!(is_redirect(MOVED_TEMPORARILY_302));
        assert!(is_client_error(BUSY_HERE_486));
        assert!(is_server_error(SERVER_TIMEOUT_504));
        assert!(is_global_failure(DECLINE_603));

        assert!(!is_global_failure(599));
        assert!(!is_global_failure(700));
    }
}
