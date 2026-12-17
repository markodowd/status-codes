//! Descriptive WebSocket close codes, for code readability.
//!
//! See:
//! - RFC 6455 - <https://www.rfc-editor.org/rfc/rfc6455#section-7.4>
//! - IANA registry - <https://www.iana.org/assignments/websocket/websocket.xhtml>
//!
//! Reason phrases use the names from the IANA registry, written out in full
//! where the registry abbreviates them: for example the registry's
//! "No Status Rcvd" is "No Status Received" here.
//!
//! Besides the codes defined by RFC 6455, this module includes the
//! general-purpose codes registered in the 3000–3999 range.
//!
//! ```
//! use status_codes::websocket;
//!
//! assert_eq!(websocket::NORMAL_CLOSURE_1000, 1000);
//! assert_eq!(websocket::reason_phrase(websocket::NORMAL_CLOSURE_1000), Some("Normal Closure"));
//! assert!(websocket::is_reserved(websocket::ABNORMAL_CLOSURE_1006));
//! assert!(websocket::is_private_use(4001));
//! ```

/// Returns `true` if `code` is in 1000–2999, the range defined by RFC 6455
/// and its extensions.
pub const fn is_protocol_defined(code: u16) -> bool {
    code >= 1000 && code <= 2999
}

/// Returns `true` if `code` is in 3000–3999, the range registered with IANA
/// for libraries, frameworks and applications.
pub const fn is_registered(code: u16) -> bool {
    code >= 3000 && code <= 3999
}

/// Returns `true` if `code` is in 4000–4999, the range for private use by
/// applications.
pub const fn is_private_use(code: u16) -> bool {
    code >= 4000 && code <= 4999
}

/// Returns `true` if `code` is reserved and must not be sent in a Close
/// frame (1004, 1005, 1006 and 1015).
pub const fn is_reserved(code: u16) -> bool {
    matches!(
        code,
        RESERVED_1004 | NO_STATUS_RECEIVED_1005 | ABNORMAL_CLOSURE_1006 | TLS_HANDSHAKE_1015
    )
}

status_codes! {
    // 1000–2999: defined by RFC 6455 and the IANA registry
    NORMAL_CLOSURE_1000 = 1000, "Normal Closure";
    GOING_AWAY_1001 = 1001, "Going Away";
    PROTOCOL_ERROR_1002 = 1002, "Protocol Error";
    UNSUPPORTED_DATA_1003 = 1003, "Unsupported Data";
    /// Reserved; must not be sent.
    RESERVED_1004 = 1004, "Reserved";
    /// Reserved; must not be sent. Means no status code was present.
    /// "No Status Rcvd" in the IANA registry.
    NO_STATUS_RECEIVED_1005 = 1005, "No Status Received";
    /// Reserved; must not be sent. Means the connection closed without a Close
    /// frame.
    ABNORMAL_CLOSURE_1006 = 1006, "Abnormal Closure";
    INVALID_FRAME_PAYLOAD_DATA_1007 = 1007, "Invalid Frame Payload Data";
    POLICY_VIOLATION_1008 = 1008, "Policy Violation";
    MESSAGE_TOO_BIG_1009 = 1009, "Message Too Big";
    /// "Mandatory Ext." in the IANA registry.
    MANDATORY_EXTENSION_1010 = 1010, "Mandatory Extension";
    INTERNAL_ERROR_1011 = 1011, "Internal Error";
    /// IANA registry.
    SERVICE_RESTART_1012 = 1012, "Service Restart";
    /// IANA registry.
    TRY_AGAIN_LATER_1013 = 1013, "Try Again Later";
    /// IANA registry. The server was acting as a gateway or proxy and received
    /// an invalid response from the upstream server, like HTTP's 502.
    BAD_GATEWAY_1014 = 1014, "Bad Gateway";
    /// Reserved; must not be sent. Means the TLS handshake failed.
    TLS_HANDSHAKE_1015 = 1015, "TLS Handshake";

    // 3000–3999: registered with IANA for libraries, frameworks and applications
    /// IANA registry.
    UNAUTHORIZED_3000 = 3000, "Unauthorized";
    /// IANA registry.
    FORBIDDEN_3003 = 3003, "Forbidden";
    /// IANA registry.
    TIMEOUT_3008 = 3008, "Timeout";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(NORMAL_CLOSURE_1000, 1000);
        assert_eq!(POLICY_VIOLATION_1008, 1008);
        assert_eq!(TLS_HANDSHAKE_1015, 1015);
    }

    #[test]
    fn ranges() {
        assert!(is_protocol_defined(NORMAL_CLOSURE_1000));
        assert!(is_protocol_defined(2999));
        assert!(is_registered(3000));
        assert!(is_private_use(4999));

        assert!(!is_protocol_defined(999));
        assert!(!is_registered(2999));
        assert!(!is_private_use(5000));
    }

    #[test]
    fn reserved() {
        assert!(is_reserved(RESERVED_1004));
        assert!(is_reserved(NO_STATUS_RECEIVED_1005));
        assert!(is_reserved(ABNORMAL_CLOSURE_1006));
        assert!(is_reserved(TLS_HANDSHAKE_1015));
        assert!(!is_reserved(NORMAL_CLOSURE_1000));
        assert!(!is_reserved(INTERNAL_ERROR_1011));
    }

    #[test]
    fn reason_phrases() {
        assert_eq!(reason_phrase(NORMAL_CLOSURE_1000), Some("Normal Closure"));
        assert_eq!(reason_phrase(TLS_HANDSHAKE_1015), Some("TLS Handshake"));
        assert_eq!(reason_phrase(1016), None);
    }

    #[test]
    fn registered_codes() {
        assert_eq!(UNAUTHORIZED_3000, 3000);
        assert_eq!(FORBIDDEN_3003, 3003);
        assert_eq!(TIMEOUT_3008, 3008);

        assert!(is_registered(UNAUTHORIZED_3000));
        assert!(is_registered(FORBIDDEN_3003));
        assert!(is_registered(TIMEOUT_3008));
        assert!(!is_reserved(UNAUTHORIZED_3000));

        assert_eq!(reason_phrase(UNAUTHORIZED_3000), Some("Unauthorized"));
        assert_eq!(reason_phrase(TIMEOUT_3008), Some("Timeout"));
        // Unassigned codes in the registered range have no phrase.
        assert_eq!(reason_phrase(3001), None);
    }
}
