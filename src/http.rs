//! Descriptive HTTP status codes, for code readability.
//!
//! Inspired by the Django REST framework `status` module.
//!
//! See:
//! - RFC 2616 - <https://www.w3.org/Protocols/rfc2616/rfc2616-sec10.html>
//! - RFC 6585 - <https://tools.ietf.org/html/rfc6585>
//! - RFC 4918 - <https://tools.ietf.org/html/rfc4918>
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
    PROCESSING_102 = 102, "Processing";
    EARLY_HINTS_103 = 103, "Early Hints";

    // 2xx Success
    OK_200 = 200, "OK";
    CREATED_201 = 201, "Created";
    ACCEPTED_202 = 202, "Accepted";
    NON_AUTHORITATIVE_INFORMATION_203 = 203, "Non-Authoritative Information";
    NO_CONTENT_204 = 204, "No Content";
    RESET_CONTENT_205 = 205, "Reset Content";
    PARTIAL_CONTENT_206 = 206, "Partial Content";
    MULTI_STATUS_207 = 207, "Multi-Status";
    ALREADY_REPORTED_208 = 208, "Already Reported";
    IM_USED_226 = 226, "IM Used";

    // 3xx Redirection
    MULTIPLE_CHOICES_300 = 300, "Multiple Choices";
    MOVED_PERMANENTLY_301 = 301, "Moved Permanently";
    FOUND_302 = 302, "Found";
    SEE_OTHER_303 = 303, "See Other";
    NOT_MODIFIED_304 = 304, "Not Modified";
    USE_PROXY_305 = 305, "Use Proxy";
    RESERVED_306 = 306, "Reserved";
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
    REQUEST_ENTITY_TOO_LARGE_413 = 413, "Request Entity Too Large";
    REQUEST_URI_TOO_LONG_414 = 414, "Request-URI Too Long";
    UNSUPPORTED_MEDIA_TYPE_415 = 415, "Unsupported Media Type";
    REQUESTED_RANGE_NOT_SATISFIABLE_416 = 416, "Requested Range Not Satisfiable";
    EXPECTATION_FAILED_417 = 417, "Expectation Failed";
    IM_A_TEAPOT_418 = 418, "I'm a teapot";
    MISDIRECTED_REQUEST_421 = 421, "Misdirected Request";
    UNPROCESSABLE_ENTITY_422 = 422, "Unprocessable Entity";
    LOCKED_423 = 423, "Locked";
    FAILED_DEPENDENCY_424 = 424, "Failed Dependency";
    TOO_EARLY_425 = 425, "Too Early";
    UPGRADE_REQUIRED_426 = 426, "Upgrade Required";
    PRECONDITION_REQUIRED_428 = 428, "Precondition Required";
    TOO_MANY_REQUESTS_429 = 429, "Too Many Requests";
    REQUEST_HEADER_FIELDS_TOO_LARGE_431 = 431, "Request Header Fields Too Large";
    UNAVAILABLE_FOR_LEGAL_REASONS_451 = 451, "Unavailable For Legal Reasons";

    // 5xx Server Error
    INTERNAL_SERVER_ERROR_500 = 500, "Internal Server Error";
    NOT_IMPLEMENTED_501 = 501, "Not Implemented";
    BAD_GATEWAY_502 = 502, "Bad Gateway";
    SERVICE_UNAVAILABLE_503 = 503, "Service Unavailable";
    GATEWAY_TIMEOUT_504 = 504, "Gateway Timeout";
    HTTP_VERSION_NOT_SUPPORTED_505 = 505, "HTTP Version Not Supported";
    VARIANT_ALSO_NEGOTIATES_506 = 506, "Variant Also Negotiates";
    INSUFFICIENT_STORAGE_507 = 507, "Insufficient Storage";
    LOOP_DETECTED_508 = 508, "Loop Detected";
    BANDWIDTH_LIMIT_EXCEEDED_509 = 509, "Bandwidth Limit Exceeded";
    NOT_EXTENDED_510 = 510, "Not Extended";
    NETWORK_AUTHENTICATION_REQUIRED_511 = 511, "Network Authentication Required";
}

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
}
