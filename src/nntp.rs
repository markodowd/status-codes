//! Descriptive NNTP response codes, for code readability.
//!
//! Codes come from RFC 3977 unless a doc comment names a later RFC.
//!
//! See:
//! - RFC 3977 - <https://www.rfc-editor.org/rfc/rfc3977#section-3.2>
//! - RFC 4642 - <https://www.rfc-editor.org/rfc/rfc4642> (STARTTLS)
//! - RFC 4643 - <https://www.rfc-editor.org/rfc/rfc4643> (AUTHINFO)
//! - RFC 4644 - <https://www.rfc-editor.org/rfc/rfc4644> (streaming)
//! - RFC 8054 - <https://www.rfc-editor.org/rfc/rfc8054> (COMPRESS)
//!
//! ```
//! use status_codes::nntp;
//!
//! assert_eq!(nntp::ARTICLE_FOLLOWS_220, 220);
//! assert_eq!(nntp::reason_phrase(nntp::ARTICLE_FOLLOWS_220), Some("Article Follows"));
//! assert!(nntp::is_command_failed(nntp::NO_SUCH_NEWSGROUP_411));
//! ```

/// Returns `true` if `code` is a 1xx informative message.
pub const fn is_informative(code: u16) -> bool {
    code >= 100 && code <= 199
}

/// Returns `true` if `code` is a 2xx reply: the command completed OK.
pub const fn is_completed(code: u16) -> bool {
    code >= 200 && code <= 299
}

/// Returns `true` if `code` is a 3xx reply: the command is OK so far and
/// the client should send the rest of it.
pub const fn is_continue(code: u16) -> bool {
    code >= 300 && code <= 399
}

/// Returns `true` if `code` is a 4xx reply: the command was valid but could
/// not be performed.
pub const fn is_command_failed(code: u16) -> bool {
    code >= 400 && code <= 499
}

/// Returns `true` if `code` is a 5xx reply: the command is unknown,
/// unsupported, unavailable, or has a syntax error.
pub const fn is_command_error(code: u16) -> bool {
    code >= 500 && code <= 599
}

status_codes! {
    // 1xx Informative
    HELP_TEXT_FOLLOWS_100 = 100, "Help Text Follows";
    CAPABILITY_LIST_FOLLOWS_101 = 101, "Capability List Follows";
    SERVER_DATE_AND_TIME_111 = 111, "Server Date And Time";

    // 2xx Command Completed OK
    SERVICE_AVAILABLE_POSTING_ALLOWED_200 = 200, "Service Available, Posting Allowed";
    SERVICE_AVAILABLE_POSTING_PROHIBITED_201 = 201, "Service Available, Posting Prohibited";
    /// RFC 4644.
    STREAMING_PERMITTED_203 = 203, "Streaming Permitted";
    CONNECTION_CLOSING_205 = 205, "Connection Closing";
    /// RFC 8054.
    COMPRESSION_ACTIVE_206 = 206, "Compression Active";
    GROUP_SELECTED_211 = 211, "Group Selected";
    INFORMATION_FOLLOWS_215 = 215, "Information Follows";
    ARTICLE_FOLLOWS_220 = 220, "Article Follows";
    HEADERS_FOLLOW_221 = 221, "Headers Follow";
    BODY_FOLLOWS_222 = 222, "Body Follows";
    ARTICLE_EXISTS_AND_SELECTED_223 = 223, "Article Exists And Selected";
    OVERVIEW_INFORMATION_FOLLOWS_224 = 224, "Overview Information Follows";
    HEADER_FIELDS_FOLLOW_225 = 225, "Header Fields Follow";
    NEW_ARTICLES_FOLLOW_230 = 230, "New Articles Follow";
    NEW_NEWSGROUPS_FOLLOW_231 = 231, "New Newsgroups Follow";
    ARTICLE_TRANSFERRED_235 = 235, "Article Transferred";
    /// RFC 4644.
    SEND_ARTICLE_238 = 238, "Send Article";
    /// RFC 4644.
    ARTICLE_TRANSFERRED_239 = 239, "Article Transferred";
    ARTICLE_RECEIVED_240 = 240, "Article Received";
    /// RFC 4643.
    AUTHENTICATION_ACCEPTED_281 = 281, "Authentication Accepted";
    /// RFC 4643.
    AUTHENTICATION_ACCEPTED_WITH_DATA_283 = 283, "Authentication Accepted With Data";

    // 3xx Command OK So Far
    SEND_ARTICLE_TO_TRANSFER_335 = 335, "Send Article To Transfer";
    SEND_ARTICLE_TO_POST_340 = 340, "Send Article To Post";
    /// RFC 4643.
    PASSWORD_REQUIRED_381 = 381, "Password Required";
    /// RFC 4642.
    CONTINUE_WITH_TLS_382 = 382, "Continue With TLS";
    /// RFC 4643.
    CONTINUE_WITH_SASL_383 = 383, "Continue With SASL";

    // 4xx Command Failed
    SERVICE_NOT_AVAILABLE_400 = 400, "Service Not Available";
    WRONG_MODE_401 = 401, "Wrong Mode";
    INTERNAL_FAULT_403 = 403, "Internal Fault";
    NO_SUCH_NEWSGROUP_411 = 411, "No Such Newsgroup";
    NO_NEWSGROUP_SELECTED_412 = 412, "No Newsgroup Selected";
    CURRENT_ARTICLE_NUMBER_INVALID_420 = 420, "Current Article Number Invalid";
    NO_NEXT_ARTICLE_421 = 421, "No Next Article";
    NO_PREVIOUS_ARTICLE_422 = 422, "No Previous Article";
    NO_ARTICLE_WITH_NUMBER_423 = 423, "No Article With Number";
    NO_ARTICLE_WITH_MESSAGE_ID_430 = 430, "No Article With Message-ID";
    /// RFC 4644.
    TRY_AGAIN_LATER_431 = 431, "Try Again Later";
    ARTICLE_NOT_WANTED_435 = 435, "Article Not Wanted";
    TRANSFER_NOT_POSSIBLE_TRY_LATER_436 = 436, "Transfer Not Possible, Try Again Later";
    TRANSFER_REJECTED_DO_NOT_RETRY_437 = 437, "Transfer Rejected, Do Not Retry";
    /// RFC 4644.
    ARTICLE_NOT_WANTED_438 = 438, "Article Not Wanted";
    /// RFC 4644.
    TRANSFER_REJECTED_439 = 439, "Transfer Rejected";
    POSTING_NOT_PERMITTED_440 = 440, "Posting Not Permitted";
    POSTING_FAILED_441 = 441, "Posting Failed";
    AUTHENTICATION_REQUIRED_480 = 480, "Authentication Required";
    /// RFC 4643.
    AUTHENTICATION_FAILED_481 = 481, "Authentication Failed";
    /// RFC 4643.
    AUTHENTICATION_OUT_OF_SEQUENCE_482 = 482, "Authentication Out Of Sequence";
    PRIVACY_REQUIRED_483 = 483, "Privacy Required";

    // 5xx Command Error
    UNKNOWN_COMMAND_500 = 500, "Unknown Command";
    SYNTAX_ERROR_501 = 501, "Syntax Error";
    /// Means "service permanently unavailable" only on the initial connection
    /// and after `MODE READER`, when the server then closes the connection.
    /// After any other command it means the command is not permitted, which
    /// RFC 4642, RFC 4643 and RFC 8054 call "Command Unavailable".
    SERVICE_PERMANENTLY_UNAVAILABLE_502 = 502, "Service Permanently Unavailable";
    FEATURE_NOT_SUPPORTED_503 = 503, "Feature Not Supported";
    BASE64_ENCODING_ERROR_504 = 504, "Base64 Encoding Error";
    /// RFC 4642.
    CANNOT_INITIATE_TLS_580 = 580, "Cannot Initiate TLS Negotiation";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(CAPABILITY_LIST_FOLLOWS_101, 101);
        assert_eq!(ARTICLE_FOLLOWS_220, 220);
        assert_eq!(BASE64_ENCODING_ERROR_504, 504);
        assert_eq!(COMPRESSION_ACTIVE_206, 206);
        assert_eq!(CANNOT_INITIATE_TLS_580, 580);
    }

    #[test]
    fn classes() {
        assert!(is_informative(HELP_TEXT_FOLLOWS_100));
        assert!(is_completed(GROUP_SELECTED_211));
        assert!(is_continue(SEND_ARTICLE_TO_POST_340));
        assert!(is_command_failed(NO_SUCH_NEWSGROUP_411));
        assert!(is_command_error(UNKNOWN_COMMAND_500));
        assert!(is_completed(COMPRESSION_ACTIVE_206));
        assert!(is_command_error(CANNOT_INITIATE_TLS_580));
        assert!(!is_command_error(600));
    }

    #[test]
    fn reason_phrases() {
        assert_eq!(reason_phrase(ARTICLE_FOLLOWS_220), Some("Article Follows"));
        assert_eq!(
            reason_phrase(NO_ARTICLE_WITH_MESSAGE_ID_430),
            Some("No Article With Message-ID")
        );
        assert_eq!(reason_phrase(299), None);
    }
}
