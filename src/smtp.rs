//! Descriptive SMTP reply codes, for code readability.
//!
//! See:
//! - RFC 5321 - <https://www.rfc-editor.org/rfc/rfc5321#section-4.2.3>
//! - RFC 4954 - <https://www.rfc-editor.org/rfc/rfc4954#section-6> (AUTH)
//! - RFC 7504 - <https://www.rfc-editor.org/rfc/rfc7504> (521 and 556)
//!
//! ```
//! use status_codes::smtp;
//!
//! assert_eq!(smtp::OK_250, 250);
//! assert!(smtp::is_transient_negative(smtp::MAILBOX_BUSY_450));
//! ```

pub use crate::reply::{
    is_permanent_negative, is_positive_completion, is_positive_intermediate,
    is_positive_preliminary, is_transient_negative,
};

// 2xx Positive Completion
pub const SYSTEM_STATUS_211: u16 = 211;
pub const HELP_MESSAGE_214: u16 = 214;
pub const SERVICE_READY_220: u16 = 220;
pub const SERVICE_CLOSING_TRANSMISSION_CHANNEL_221: u16 = 221;
/// RFC 4954.
pub const AUTHENTICATION_SUCCEEDED_235: u16 = 235;
pub const OK_250: u16 = 250;
pub const USER_NOT_LOCAL_WILL_FORWARD_251: u16 = 251;
pub const CANNOT_VRFY_USER_252: u16 = 252;

// 3xx Positive Intermediate
/// RFC 4954.
pub const SERVER_CHALLENGE_334: u16 = 334;
pub const START_MAIL_INPUT_354: u16 = 354;

// 4xx Transient Negative Completion
pub const SERVICE_NOT_AVAILABLE_421: u16 = 421;
/// RFC 4954.
pub const PASSWORD_TRANSITION_NEEDED_432: u16 = 432;
pub const MAILBOX_BUSY_450: u16 = 450;
pub const LOCAL_ERROR_IN_PROCESSING_451: u16 = 451;
pub const INSUFFICIENT_SYSTEM_STORAGE_452: u16 = 452;
/// RFC 4954.
pub const TEMPORARY_AUTHENTICATION_FAILURE_454: u16 = 454;
pub const UNABLE_TO_ACCOMMODATE_PARAMETERS_455: u16 = 455;

// 5xx Permanent Negative Completion
pub const SYNTAX_ERROR_COMMAND_UNRECOGNIZED_500: u16 = 500;
pub const SYNTAX_ERROR_IN_PARAMETERS_501: u16 = 501;
pub const COMMAND_NOT_IMPLEMENTED_502: u16 = 502;
pub const BAD_SEQUENCE_OF_COMMANDS_503: u16 = 503;
pub const COMMAND_PARAMETER_NOT_IMPLEMENTED_504: u16 = 504;
/// RFC 7504.
pub const HOST_DOES_NOT_ACCEPT_MAIL_521: u16 = 521;
/// RFC 4954.
pub const AUTHENTICATION_REQUIRED_530: u16 = 530;
/// RFC 4954.
pub const AUTHENTICATION_MECHANISM_TOO_WEAK_534: u16 = 534;
/// RFC 4954.
pub const AUTHENTICATION_CREDENTIALS_INVALID_535: u16 = 535;
/// RFC 4954.
pub const ENCRYPTION_REQUIRED_538: u16 = 538;
pub const MAILBOX_UNAVAILABLE_550: u16 = 550;
pub const USER_NOT_LOCAL_551: u16 = 551;
pub const EXCEEDED_STORAGE_ALLOCATION_552: u16 = 552;
pub const MAILBOX_NAME_NOT_ALLOWED_553: u16 = 553;
pub const TRANSACTION_FAILED_554: u16 = 554;
pub const PARAMETERS_NOT_RECOGNIZED_555: u16 = 555;
/// RFC 7504.
pub const DOMAIN_DOES_NOT_ACCEPT_MAIL_556: u16 = 556;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(SERVICE_READY_220, 220);
        assert_eq!(START_MAIL_INPUT_354, 354);
        assert_eq!(MAILBOX_UNAVAILABLE_550, 550);
    }

    #[test]
    fn categories() {
        assert!(is_positive_completion(OK_250));
        assert!(is_positive_intermediate(START_MAIL_INPUT_354));
        assert!(is_transient_negative(MAILBOX_BUSY_450));
        assert!(is_permanent_negative(TRANSACTION_FAILED_554));
    }
}
