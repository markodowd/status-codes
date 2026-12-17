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
//! assert_eq!(sip::reason_phrase(sip::RINGING_180), Some("Ringing"));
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

status_codes! {
    // 1xx Provisional
    TRYING_100 = 100, "Trying";
    RINGING_180 = 180, "Ringing";
    CALL_IS_BEING_FORWARDED_181 = 181, "Call Is Being Forwarded";
    QUEUED_182 = 182, "Queued";
    SESSION_PROGRESS_183 = 183, "Session Progress";
    /// RFC 6228.
    EARLY_DIALOG_TERMINATED_199 = 199, "Early Dialog Terminated";

    // 2xx Success
    OK_200 = 200, "OK";
    /// RFC 3265 (deprecated by RFC 6665).
    ACCEPTED_202 = 202, "Accepted";
    /// RFC 5839.
    NO_NOTIFICATION_204 = 204, "No Notification";

    // 3xx Redirection
    MULTIPLE_CHOICES_300 = 300, "Multiple Choices";
    MOVED_PERMANENTLY_301 = 301, "Moved Permanently";
    MOVED_TEMPORARILY_302 = 302, "Moved Temporarily";
    USE_PROXY_305 = 305, "Use Proxy";
    ALTERNATIVE_SERVICE_380 = 380, "Alternative Service";

    // 4xx Client Error
    BAD_REQUEST_400 = 400, "Bad Request";
    UNAUTHORIZED_401 = 401, "Unauthorized";
    PAYMENT_REQUIRED_402 = 402, "Payment Required";
    FORBIDDEN_403 = 403, "Forbidden";
    NOT_FOUND_404 = 404, "Not Found";
    METHOD_NOT_ALLOWED_405 = 405, "Method Not Allowed";
    NOT_ACCEPTABLE_406 = 406, "Not Acceptable";
    PROXY_AUTHENTICATION_REQUIRED_407 = 407, "Proxy Authentication Required";
    REQUEST_TIMEOUT_408 = 408, "Request Timeout";
    GONE_410 = 410, "Gone";
    /// RFC 3903.
    CONDITIONAL_REQUEST_FAILED_412 = 412, "Conditional Request Failed";
    REQUEST_ENTITY_TOO_LARGE_413 = 413, "Request Entity Too Large";
    REQUEST_URI_TOO_LONG_414 = 414, "Request-URI Too Long";
    UNSUPPORTED_MEDIA_TYPE_415 = 415, "Unsupported Media Type";
    UNSUPPORTED_URI_SCHEME_416 = 416, "Unsupported URI Scheme";
    /// RFC 4412.
    UNKNOWN_RESOURCE_PRIORITY_417 = 417, "Unknown Resource-Priority";
    BAD_EXTENSION_420 = 420, "Bad Extension";
    EXTENSION_REQUIRED_421 = 421, "Extension Required";
    /// RFC 4028.
    SESSION_INTERVAL_TOO_SMALL_422 = 422, "Session Interval Too Small";
    INTERVAL_TOO_BRIEF_423 = 423, "Interval Too Brief";
    /// RFC 6442.
    BAD_LOCATION_INFORMATION_424 = 424, "Bad Location Information";
    /// RFC 8876.
    BAD_ALERT_MESSAGE_425 = 425, "Bad Alert Message";
    /// RFC 8224.
    USE_IDENTITY_HEADER_428 = 428, "Use Identity Header";
    /// RFC 3892.
    PROVIDE_REFERRER_IDENTITY_429 = 429, "Provide Referrer Identity";
    /// RFC 5626.
    FLOW_FAILED_430 = 430, "Flow Failed";
    /// RFC 5079.
    ANONYMITY_DISALLOWED_433 = 433, "Anonymity Disallowed";
    /// RFC 8224.
    BAD_IDENTITY_INFO_436 = 436, "Bad Identity Info";
    /// RFC 8224.
    UNSUPPORTED_CREDENTIAL_437 = 437, "Unsupported Credential";
    /// RFC 8224.
    INVALID_IDENTITY_HEADER_438 = 438, "Invalid Identity Header";
    /// RFC 5626.
    FIRST_HOP_LACKS_OUTBOUND_SUPPORT_439 = 439, "First Hop Lacks Outbound Support";
    /// RFC 5393.
    MAX_BREADTH_EXCEEDED_440 = 440, "Max-Breadth Exceeded";
    /// RFC 6086.
    BAD_INFO_PACKAGE_469 = 469, "Bad Info Package";
    /// RFC 5360.
    CONSENT_NEEDED_470 = 470, "Consent Needed";
    TEMPORARILY_UNAVAILABLE_480 = 480, "Temporarily Unavailable";
    CALL_TRANSACTION_DOES_NOT_EXIST_481 = 481, "Call/Transaction Does Not Exist";
    LOOP_DETECTED_482 = 482, "Loop Detected";
    TOO_MANY_HOPS_483 = 483, "Too Many Hops";
    ADDRESS_INCOMPLETE_484 = 484, "Address Incomplete";
    AMBIGUOUS_485 = 485, "Ambiguous";
    BUSY_HERE_486 = 486, "Busy Here";
    REQUEST_TERMINATED_487 = 487, "Request Terminated";
    NOT_ACCEPTABLE_HERE_488 = 488, "Not Acceptable Here";
    /// RFC 6665.
    BAD_EVENT_489 = 489, "Bad Event";
    REQUEST_PENDING_491 = 491, "Request Pending";
    UNDECIPHERABLE_493 = 493, "Undecipherable";
    /// RFC 3329.
    SECURITY_AGREEMENT_REQUIRED_494 = 494, "Security Agreement Required";

    // 5xx Server Error
    SERVER_INTERNAL_ERROR_500 = 500, "Server Internal Error";
    NOT_IMPLEMENTED_501 = 501, "Not Implemented";
    BAD_GATEWAY_502 = 502, "Bad Gateway";
    SERVICE_UNAVAILABLE_503 = 503, "Service Unavailable";
    SERVER_TIMEOUT_504 = 504, "Server Time-out";
    VERSION_NOT_SUPPORTED_505 = 505, "Version Not Supported";
    MESSAGE_TOO_LARGE_513 = 513, "Message Too Large";
    /// RFC 8599.
    PUSH_NOTIFICATION_SERVICE_NOT_SUPPORTED_555 = 555, "Push Notification Service Not Supported";
    /// RFC 3312.
    PRECONDITION_FAILURE_580 = 580, "Precondition Failure";

    // 6xx Global Failure
    BUSY_EVERYWHERE_600 = 600, "Busy Everywhere";
    DECLINE_603 = 603, "Decline";
    DOES_NOT_EXIST_ANYWHERE_604 = 604, "Does Not Exist Anywhere";
    NOT_ACCEPTABLE_606 = 606, "Not Acceptable";
    /// RFC 8197.
    UNWANTED_607 = 607, "Unwanted";
    /// RFC 8688.
    REJECTED_608 = 608, "Rejected";
}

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

    #[test]
    fn reason_phrases() {
        assert_eq!(reason_phrase(RINGING_180), Some("Ringing"));
        assert_eq!(
            reason_phrase(CALL_TRANSACTION_DOES_NOT_EXIST_481),
            Some("Call/Transaction Does Not Exist")
        );
        assert_eq!(reason_phrase(299), None);
    }
}
