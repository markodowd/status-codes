//! Descriptive HTTP status codes, for code readability.
//!
//! Inspired by the Django REST framework `status` module. Names and reason
//! phrases follow RFC 9110, the current HTTP specification. Codes come from
//! RFC 9110 unless a doc comment names another RFC.
//!
//! Some codes were renamed in RFC 9110. Their older names, used by RFC 2616
//! and Django REST framework, are still available but deprecated: for
//! example `REQUEST_ENTITY_TOO_LARGE_413` is now [`CONTENT_TOO_LARGE_413`].
//!
//! See:
//! - RFC 9110 - <https://www.rfc-editor.org/rfc/rfc9110#section-15>
//! - IANA registry - <https://www.iana.org/assignments/http-status-codes>
//!
//! ```
//! use status_codes::http;
//!
//! assert_eq!(http::NOT_FOUND_404, 404);
//! assert_eq!(http::reason_phrase(http::NOT_FOUND_404), Some("Not Found"));
//! assert!(http::is_client_error(http::NOT_FOUND_404));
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
    SWITCHING_PROTOCOLS_101 = 101, "Switching Protocols";
    /// RFC 2518.
    PROCESSING_102 = 102, "Processing";
    /// RFC 8297.
    EARLY_HINTS_103 = 103, "Early Hints";

    // 2xx Success
    OK_200 = 200, "OK";
    CREATED_201 = 201, "Created";
    ACCEPTED_202 = 202, "Accepted";
    NON_AUTHORITATIVE_INFORMATION_203 = 203, "Non-Authoritative Information";
    NO_CONTENT_204 = 204, "No Content";
    RESET_CONTENT_205 = 205, "Reset Content";
    PARTIAL_CONTENT_206 = 206, "Partial Content";
    /// RFC 4918.
    MULTI_STATUS_207 = 207, "Multi-Status";
    /// RFC 5842.
    ALREADY_REPORTED_208 = 208, "Already Reported";
    /// RFC 3229.
    IM_USED_226 = 226, "IM Used";

    // 3xx Redirection
    MULTIPLE_CHOICES_300 = 300, "Multiple Choices";
    MOVED_PERMANENTLY_301 = 301, "Moved Permanently";
    FOUND_302 = 302, "Found";
    SEE_OTHER_303 = 303, "See Other";
    NOT_MODIFIED_304 = 304, "Not Modified";
    USE_PROXY_305 = 305, "Use Proxy";
    /// Used in an earlier draft of HTTP; no longer used.
    UNUSED_306 = 306, "Unused";
    TEMPORARY_REDIRECT_307 = 307, "Temporary Redirect";
    PERMANENT_REDIRECT_308 = 308, "Permanent Redirect";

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
    CONFLICT_409 = 409, "Conflict";
    GONE_410 = 410, "Gone";
    LENGTH_REQUIRED_411 = 411, "Length Required";
    PRECONDITION_FAILED_412 = 412, "Precondition Failed";
    /// Called "Request Entity Too Large" before RFC 9110.
    CONTENT_TOO_LARGE_413 = 413, "Content Too Large";
    /// Called "Request-URI Too Long" before RFC 9110.
    URI_TOO_LONG_414 = 414, "URI Too Long";
    UNSUPPORTED_MEDIA_TYPE_415 = 415, "Unsupported Media Type";
    /// Called "Requested Range Not Satisfiable" before RFC 9110.
    RANGE_NOT_SATISFIABLE_416 = 416, "Range Not Satisfiable";
    EXPECTATION_FAILED_417 = 417, "Expectation Failed";
    /// RFC 2324, an April Fools' joke. RFC 9110 lists 418 as "(Unused)" but
    /// reserves it because it is widely implemented.
    IM_A_TEAPOT_418 = 418, "I'm a teapot";
    MISDIRECTED_REQUEST_421 = 421, "Misdirected Request";
    /// Called "Unprocessable Entity" before RFC 9110.
    UNPROCESSABLE_CONTENT_422 = 422, "Unprocessable Content";
    /// RFC 4918.
    LOCKED_423 = 423, "Locked";
    /// RFC 4918.
    FAILED_DEPENDENCY_424 = 424, "Failed Dependency";
    /// RFC 8470.
    TOO_EARLY_425 = 425, "Too Early";
    UPGRADE_REQUIRED_426 = 426, "Upgrade Required";
    /// RFC 6585.
    PRECONDITION_REQUIRED_428 = 428, "Precondition Required";
    /// RFC 6585.
    TOO_MANY_REQUESTS_429 = 429, "Too Many Requests";
    /// RFC 6585.
    REQUEST_HEADER_FIELDS_TOO_LARGE_431 = 431, "Request Header Fields Too Large";
    /// RFC 7725.
    UNAVAILABLE_FOR_LEGAL_REASONS_451 = 451, "Unavailable For Legal Reasons";

    // 5xx Server Error
    INTERNAL_SERVER_ERROR_500 = 500, "Internal Server Error";
    NOT_IMPLEMENTED_501 = 501, "Not Implemented";
    BAD_GATEWAY_502 = 502, "Bad Gateway";
    SERVICE_UNAVAILABLE_503 = 503, "Service Unavailable";
    GATEWAY_TIMEOUT_504 = 504, "Gateway Timeout";
    HTTP_VERSION_NOT_SUPPORTED_505 = 505, "HTTP Version Not Supported";
    /// RFC 2295.
    VARIANT_ALSO_NEGOTIATES_506 = 506, "Variant Also Negotiates";
    /// RFC 4918.
    INSUFFICIENT_STORAGE_507 = 507, "Insufficient Storage";
    /// RFC 5842.
    LOOP_DETECTED_508 = 508, "Loop Detected";
    /// Unofficial: used by some servers, but not in any RFC or the IANA
    /// registry.
    BANDWIDTH_LIMIT_EXCEEDED_509 = 509, "Bandwidth Limit Exceeded";
    /// RFC 2774 (historic).
    NOT_EXTENDED_510 = 510, "Not Extended";
    /// RFC 6585.
    NETWORK_AUTHENTICATION_REQUIRED_511 = 511, "Network Authentication Required";
}

// Names used before RFC 9110. These are plain constants rather than entries in
// `status_codes!`, because each number can only appear there once.

#[deprecated(
    since = "0.2.0",
    note = "renamed to `UNUSED_306`, the name used by RFC 9110"
)]
pub const RESERVED_306: u16 = UNUSED_306;
#[deprecated(
    since = "0.2.0",
    note = "renamed to `CONTENT_TOO_LARGE_413` in RFC 9110"
)]
pub const REQUEST_ENTITY_TOO_LARGE_413: u16 = CONTENT_TOO_LARGE_413;
#[deprecated(since = "0.2.0", note = "renamed to `URI_TOO_LONG_414` in RFC 9110")]
pub const REQUEST_URI_TOO_LONG_414: u16 = URI_TOO_LONG_414;
#[deprecated(
    since = "0.2.0",
    note = "renamed to `RANGE_NOT_SATISFIABLE_416` in RFC 9110"
)]
pub const REQUESTED_RANGE_NOT_SATISFIABLE_416: u16 = RANGE_NOT_SATISFIABLE_416;
#[deprecated(
    since = "0.2.0",
    note = "renamed to `UNPROCESSABLE_CONTENT_422` in RFC 9110"
)]
pub const UNPROCESSABLE_ENTITY_422: u16 = UNPROCESSABLE_CONTENT_422;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(CONTINUE_100, 100);
        assert_eq!(OK_200, 200);
        assert_eq!(NOT_FOUND_404, 404);
        assert_eq!(NETWORK_AUTHENTICATION_REQUIRED_511, 511);
    }

    #[test]
    fn classes() {
        assert!(is_informational(CONTINUE_100));
        assert!(is_success(OK_200));
        assert!(is_redirect(FOUND_302));
        assert!(is_client_error(IM_A_TEAPOT_418));
        assert!(is_server_error(BAD_GATEWAY_502));

        assert!(!is_success(99));
        assert!(!is_informational(200));
        assert!(!is_server_error(600));
    }

    #[test]
    fn reason_phrases() {
        assert_eq!(reason_phrase(NOT_FOUND_404), Some("Not Found"));
        assert_eq!(reason_phrase(IM_A_TEAPOT_418), Some("I'm a teapot"));
        assert_eq!(reason_phrase(299), None);
    }

    #[test]
    fn rfc_9110_names() {
        assert_eq!(
            reason_phrase(CONTENT_TOO_LARGE_413),
            Some("Content Too Large")
        );
        assert_eq!(reason_phrase(URI_TOO_LONG_414), Some("URI Too Long"));
        assert_eq!(
            reason_phrase(RANGE_NOT_SATISFIABLE_416),
            Some("Range Not Satisfiable")
        );
        assert_eq!(
            reason_phrase(UNPROCESSABLE_CONTENT_422),
            Some("Unprocessable Content")
        );
        assert_eq!(reason_phrase(UNUSED_306), Some("Unused"));
    }

    #[test]
    #[allow(deprecated)]
    fn deprecated_names_keep_their_values() {
        assert_eq!(RESERVED_306, 306);
        assert_eq!(REQUEST_ENTITY_TOO_LARGE_413, 413);
        assert_eq!(REQUEST_URI_TOO_LONG_414, 414);
        assert_eq!(REQUESTED_RANGE_NOT_SATISFIABLE_416, 416);
        assert_eq!(UNPROCESSABLE_ENTITY_422, 422);
    }
}
