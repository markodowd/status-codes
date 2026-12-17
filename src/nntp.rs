//! Descriptive NNTP response codes, for code readability.
//!
//! Codes come from RFC 3977 unless a doc comment names a later RFC.
//!
//! See:
//! - RFC 3977 - <https://www.rfc-editor.org/rfc/rfc3977#section-3.2>
//! - RFC 4642 - <https://www.rfc-editor.org/rfc/rfc4642> (STARTTLS)
//! - RFC 4643 - <https://www.rfc-editor.org/rfc/rfc4643> (AUTHINFO)
//! - RFC 4644 - <https://www.rfc-editor.org/rfc/rfc4644> (streaming)
//!
//! ```
//! use status_codes::nntp;
//!
//! assert_eq!(nntp::ARTICLE_FOLLOWS_220, 220);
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

// 1xx Informative
pub const HELP_TEXT_FOLLOWS_100: u16 = 100;
pub const CAPABILITY_LIST_FOLLOWS_101: u16 = 101;
pub const SERVER_DATE_AND_TIME_111: u16 = 111;

// 2xx Command Completed OK
pub const SERVICE_AVAILABLE_POSTING_ALLOWED_200: u16 = 200;
pub const SERVICE_AVAILABLE_POSTING_PROHIBITED_201: u16 = 201;
/// RFC 4644.
pub const STREAMING_PERMITTED_203: u16 = 203;
pub const CONNECTION_CLOSING_205: u16 = 205;
pub const GROUP_SELECTED_211: u16 = 211;
pub const INFORMATION_FOLLOWS_215: u16 = 215;
pub const ARTICLE_FOLLOWS_220: u16 = 220;
pub const HEADERS_FOLLOW_221: u16 = 221;
pub const BODY_FOLLOWS_222: u16 = 222;
pub const ARTICLE_EXISTS_AND_SELECTED_223: u16 = 223;
pub const OVERVIEW_INFORMATION_FOLLOWS_224: u16 = 224;
pub const HEADER_FIELDS_FOLLOW_225: u16 = 225;
pub const NEW_ARTICLES_FOLLOW_230: u16 = 230;
pub const NEW_NEWSGROUPS_FOLLOW_231: u16 = 231;
pub const ARTICLE_TRANSFERRED_235: u16 = 235;
/// RFC 4644.
pub const SEND_ARTICLE_238: u16 = 238;
/// RFC 4644.
pub const ARTICLE_TRANSFERRED_239: u16 = 239;
pub const ARTICLE_RECEIVED_240: u16 = 240;
/// RFC 4643.
pub const AUTHENTICATION_ACCEPTED_281: u16 = 281;
/// RFC 4643.
pub const AUTHENTICATION_ACCEPTED_WITH_DATA_283: u16 = 283;

// 3xx Command OK So Far
pub const SEND_ARTICLE_TO_TRANSFER_335: u16 = 335;
pub const SEND_ARTICLE_TO_POST_340: u16 = 340;
/// RFC 4643.
pub const PASSWORD_REQUIRED_381: u16 = 381;
/// RFC 4642.
pub const CONTINUE_WITH_TLS_382: u16 = 382;
/// RFC 4643.
pub const CONTINUE_WITH_SASL_383: u16 = 383;

// 4xx Command Failed
pub const SERVICE_NOT_AVAILABLE_400: u16 = 400;
pub const WRONG_MODE_401: u16 = 401;
pub const INTERNAL_FAULT_403: u16 = 403;
pub const NO_SUCH_NEWSGROUP_411: u16 = 411;
pub const NO_NEWSGROUP_SELECTED_412: u16 = 412;
pub const CURRENT_ARTICLE_NUMBER_INVALID_420: u16 = 420;
pub const NO_NEXT_ARTICLE_421: u16 = 421;
pub const NO_PREVIOUS_ARTICLE_422: u16 = 422;
pub const NO_ARTICLE_WITH_NUMBER_423: u16 = 423;
pub const NO_ARTICLE_WITH_MESSAGE_ID_430: u16 = 430;
/// RFC 4644.
pub const TRY_AGAIN_LATER_431: u16 = 431;
pub const ARTICLE_NOT_WANTED_435: u16 = 435;
pub const TRANSFER_NOT_POSSIBLE_TRY_LATER_436: u16 = 436;
pub const TRANSFER_REJECTED_DO_NOT_RETRY_437: u16 = 437;
/// RFC 4644.
pub const ARTICLE_NOT_WANTED_438: u16 = 438;
/// RFC 4644.
pub const TRANSFER_REJECTED_439: u16 = 439;
pub const POSTING_NOT_PERMITTED_440: u16 = 440;
pub const POSTING_FAILED_441: u16 = 441;
pub const AUTHENTICATION_REQUIRED_480: u16 = 480;
/// RFC 4643.
pub const AUTHENTICATION_FAILED_481: u16 = 481;
/// RFC 4643.
pub const AUTHENTICATION_OUT_OF_SEQUENCE_482: u16 = 482;
pub const PRIVACY_REQUIRED_483: u16 = 483;

// 5xx Command Error
pub const UNKNOWN_COMMAND_500: u16 = 500;
pub const SYNTAX_ERROR_501: u16 = 501;
pub const SERVICE_PERMANENTLY_UNAVAILABLE_502: u16 = 502;
pub const FEATURE_NOT_SUPPORTED_503: u16 = 503;
pub const BASE64_ENCODING_ERROR_504: u16 = 504;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(CAPABILITY_LIST_FOLLOWS_101, 101);
        assert_eq!(ARTICLE_FOLLOWS_220, 220);
        assert_eq!(BASE64_ENCODING_ERROR_504, 504);
    }

    #[test]
    fn classes() {
        assert!(is_informative(HELP_TEXT_FOLLOWS_100));
        assert!(is_completed(GROUP_SELECTED_211));
        assert!(is_continue(SEND_ARTICLE_TO_POST_340));
        assert!(is_command_failed(NO_SUCH_NEWSGROUP_411));
        assert!(is_command_error(UNKNOWN_COMMAND_500));
        assert!(!is_command_error(600));
    }
}
