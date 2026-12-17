//! Descriptive RTSP status codes, for code readability.
//!
//! Covers RTSP 2.0 (RFC 7826). Codes that only exist in RTSP 1.0
//! (RFC 2326) are marked in their doc comments.
//!
//! See:
//! - RFC 7826 - <https://www.rfc-editor.org/rfc/rfc7826#section-17>
//! - RFC 2326 - <https://www.rfc-editor.org/rfc/rfc2326#section-7.1.1>
//!
//! ```
//! use status_codes::rtsp;
//!
//! assert_eq!(rtsp::SESSION_NOT_FOUND_454, 454);
//! assert_eq!(rtsp::reason_phrase(rtsp::SESSION_NOT_FOUND_454), Some("Session Not Found"));
//! assert!(rtsp::is_client_error(rtsp::UNSUPPORTED_TRANSPORT_461));
//! ```

/// Returns `true` if `code` is in the 1xx (informational) range.
pub const fn is_informational(code: u16) -> bool {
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

status_codes! {
    // 1xx Informational
    CONTINUE_100 = 100, "Continue";

    // 2xx Success
    OK_200 = 200, "OK";
    /// RTSP 1.0 only.
    CREATED_201 = 201, "Created";
    /// RTSP 1.0 only.
    LOW_ON_STORAGE_SPACE_250 = 250, "Low On Storage Space";

    // 3xx Redirection
    /// RTSP 1.0 only.
    MULTIPLE_CHOICES_300 = 300, "Multiple Choices";
    MOVED_PERMANENTLY_301 = 301, "Moved Permanently";
    /// Called "Moved Temporarily" in RTSP 1.0.
    FOUND_302 = 302, "Found";
    SEE_OTHER_303 = 303, "See Other";
    NOT_MODIFIED_304 = 304, "Not Modified";
    USE_PROXY_305 = 305, "Use Proxy";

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
    /// RTSP 1.0 only.
    LENGTH_REQUIRED_411 = 411, "Length Required";
    PRECONDITION_FAILED_412 = 412, "Precondition Failed";
    /// Called "Request Entity Too Large" in RTSP 1.0.
    REQUEST_MESSAGE_BODY_TOO_LARGE_413 = 413, "Request Message Body Too Large";
    REQUEST_URI_TOO_LONG_414 = 414, "Request-URI Too Long";
    UNSUPPORTED_MEDIA_TYPE_415 = 415, "Unsupported Media Type";
    PARAMETER_NOT_UNDERSTOOD_451 = 451, "Parameter Not Understood";
    /// RTSP 1.0 only; reserved in RTSP 2.0.
    CONFERENCE_NOT_FOUND_452 = 452, "Conference Not Found";
    NOT_ENOUGH_BANDWIDTH_453 = 453, "Not Enough Bandwidth";
    SESSION_NOT_FOUND_454 = 454, "Session Not Found";
    METHOD_NOT_VALID_IN_THIS_STATE_455 = 455, "Method Not Valid In This State";
    HEADER_FIELD_NOT_VALID_FOR_RESOURCE_456 = 456, "Header Field Not Valid for Resource";
    INVALID_RANGE_457 = 457, "Invalid Range";
    PARAMETER_IS_READ_ONLY_458 = 458, "Parameter Is Read-Only";
    AGGREGATE_OPERATION_NOT_ALLOWED_459 = 459, "Aggregate Operation Not Allowed";
    ONLY_AGGREGATE_OPERATION_ALLOWED_460 = 460, "Only Aggregate Operation Allowed";
    UNSUPPORTED_TRANSPORT_461 = 461, "Unsupported Transport";
    DESTINATION_UNREACHABLE_462 = 462, "Destination Unreachable";
    /// RTSP 2.0. In RTSP 1.0, RFC 4567 registered 463 as "Key Management
    /// Failure"; RTSP 2.0 uses [`KEY_MANAGEMENT_ERROR_466`] for that instead.
    DESTINATION_PROHIBITED_463 = 463, "Destination Prohibited";
    /// RTSP 2.0.
    DATA_TRANSPORT_NOT_READY_YET_464 = 464, "Data Transport Not Ready Yet";
    /// RTSP 2.0.
    NOTIFICATION_REASON_UNKNOWN_465 = 465, "Notification Reason Unknown";
    /// RTSP 2.0.
    KEY_MANAGEMENT_ERROR_466 = 466, "Key Management Error";
    /// RTSP 2.0.
    CONNECTION_AUTHORIZATION_REQUIRED_470 = 470, "Connection Authorization Required";
    /// RTSP 2.0.
    CONNECTION_CREDENTIALS_NOT_ACCEPTED_471 = 471, "Connection Credentials Not Accepted";
    /// RTSP 2.0.
    FAILURE_TO_ESTABLISH_SECURE_CONNECTION_472 = 472, "Failure to Establish Secure Connection";

    // 5xx Server Error
    INTERNAL_SERVER_ERROR_500 = 500, "Internal Server Error";
    NOT_IMPLEMENTED_501 = 501, "Not Implemented";
    BAD_GATEWAY_502 = 502, "Bad Gateway";
    SERVICE_UNAVAILABLE_503 = 503, "Service Unavailable";
    GATEWAY_TIMEOUT_504 = 504, "Gateway Timeout";
    RTSP_VERSION_NOT_SUPPORTED_505 = 505, "RTSP Version Not Supported";
    OPTION_NOT_SUPPORTED_551 = 551, "Option Not Supported";
    /// RTSP 2.0.
    PROXY_UNAVAILABLE_553 = 553, "Proxy Unavailable";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(OK_200, 200);
        assert_eq!(SESSION_NOT_FOUND_454, 454);
        assert_eq!(PROXY_UNAVAILABLE_553, 553);
    }

    #[test]
    fn classes() {
        assert!(is_informational(CONTINUE_100));
        assert!(is_success(OK_200));
        assert!(is_redirect(FOUND_302));
        assert!(is_client_error(INVALID_RANGE_457));
        assert!(is_server_error(OPTION_NOT_SUPPORTED_551));
        assert!(!is_server_error(600));
    }

    #[test]
    fn reason_phrases() {
        assert_eq!(
            reason_phrase(SESSION_NOT_FOUND_454),
            Some("Session Not Found")
        );
        assert_eq!(
            reason_phrase(REQUEST_URI_TOO_LONG_414),
            Some("Request-URI Too Long")
        );
        assert_eq!(
            reason_phrase(HEADER_FIELD_NOT_VALID_FOR_RESOURCE_456),
            Some("Header Field Not Valid for Resource")
        );
        assert_eq!(
            reason_phrase(FAILURE_TO_ESTABLISH_SECURE_CONNECTION_472),
            Some("Failure to Establish Secure Connection")
        );
        assert_eq!(reason_phrase(299), None);
    }
}
