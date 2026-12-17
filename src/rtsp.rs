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

// 1xx Informational
pub const CONTINUE_100: u16 = 100;

// 2xx Success
pub const OK_200: u16 = 200;
/// RTSP 1.0 only.
pub const CREATED_201: u16 = 201;
/// RTSP 1.0 only.
pub const LOW_ON_STORAGE_SPACE_250: u16 = 250;

// 3xx Redirection
/// RTSP 1.0 only.
pub const MULTIPLE_CHOICES_300: u16 = 300;
pub const MOVED_PERMANENTLY_301: u16 = 301;
/// Called "Moved Temporarily" in RTSP 1.0.
pub const FOUND_302: u16 = 302;
pub const SEE_OTHER_303: u16 = 303;
pub const NOT_MODIFIED_304: u16 = 304;
pub const USE_PROXY_305: u16 = 305;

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
/// RTSP 1.0 only.
pub const LENGTH_REQUIRED_411: u16 = 411;
pub const PRECONDITION_FAILED_412: u16 = 412;
/// Called "Request Entity Too Large" in RTSP 1.0.
pub const REQUEST_MESSAGE_BODY_TOO_LARGE_413: u16 = 413;
pub const REQUEST_URI_TOO_LONG_414: u16 = 414;
pub const UNSUPPORTED_MEDIA_TYPE_415: u16 = 415;
pub const PARAMETER_NOT_UNDERSTOOD_451: u16 = 451;
/// RTSP 1.0 only; reserved in RTSP 2.0.
pub const CONFERENCE_NOT_FOUND_452: u16 = 452;
pub const NOT_ENOUGH_BANDWIDTH_453: u16 = 453;
pub const SESSION_NOT_FOUND_454: u16 = 454;
pub const METHOD_NOT_VALID_IN_THIS_STATE_455: u16 = 455;
pub const HEADER_FIELD_NOT_VALID_FOR_RESOURCE_456: u16 = 456;
pub const INVALID_RANGE_457: u16 = 457;
pub const PARAMETER_IS_READ_ONLY_458: u16 = 458;
pub const AGGREGATE_OPERATION_NOT_ALLOWED_459: u16 = 459;
pub const ONLY_AGGREGATE_OPERATION_ALLOWED_460: u16 = 460;
pub const UNSUPPORTED_TRANSPORT_461: u16 = 461;
pub const DESTINATION_UNREACHABLE_462: u16 = 462;
/// RTSP 2.0.
pub const DESTINATION_PROHIBITED_463: u16 = 463;
/// RTSP 2.0.
pub const DATA_TRANSPORT_NOT_READY_YET_464: u16 = 464;
/// RTSP 2.0.
pub const NOTIFICATION_REASON_UNKNOWN_465: u16 = 465;
/// RTSP 2.0.
pub const KEY_MANAGEMENT_ERROR_466: u16 = 466;
/// RTSP 2.0.
pub const CONNECTION_AUTHORIZATION_REQUIRED_470: u16 = 470;
/// RTSP 2.0.
pub const CONNECTION_CREDENTIALS_NOT_ACCEPTED_471: u16 = 471;
/// RTSP 2.0.
pub const FAILURE_TO_ESTABLISH_SECURE_CONNECTION_472: u16 = 472;

// 5xx Server Error
pub const INTERNAL_SERVER_ERROR_500: u16 = 500;
pub const NOT_IMPLEMENTED_501: u16 = 501;
pub const BAD_GATEWAY_502: u16 = 502;
pub const SERVICE_UNAVAILABLE_503: u16 = 503;
pub const GATEWAY_TIMEOUT_504: u16 = 504;
pub const RTSP_VERSION_NOT_SUPPORTED_505: u16 = 505;
pub const OPTION_NOT_SUPPORTED_551: u16 = 551;
/// RTSP 2.0.
pub const PROXY_UNAVAILABLE_553: u16 = 553;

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
}
