//! Descriptive SMTP reply codes, for code readability.
//!
//! See:
//! - RFC 5321 - <https://www.rfc-editor.org/rfc/rfc5321#section-4.2.3>
//! - RFC 4954 - <https://www.rfc-editor.org/rfc/rfc4954#section-6> (AUTH)
//! - RFC 7504 - <https://www.rfc-editor.org/rfc/rfc7504> (521 and 556)
//! - RFC 3207 - <https://www.rfc-editor.org/rfc/rfc3207#section-4> (STARTTLS;
//!   reuses 454 and 530, see their documentation)
//!
//! ```
//! use status_codes::smtp;
//!
//! assert_eq!(smtp::OK_250, 250);
//! assert_eq!(smtp::reason_phrase(smtp::OK_250), Some("OK"));
//! assert!(smtp::is_transient_negative(smtp::MAILBOX_BUSY_450));
//! ```

pub use crate::reply::{
    is_permanent_negative, is_positive_completion, is_positive_intermediate,
    is_positive_preliminary, is_transient_negative,
};

status_codes! {
    // 2xx Positive Completion
    SYSTEM_STATUS_211 = 211, "System Status";
    HELP_MESSAGE_214 = 214, "Help Message";
    SERVICE_READY_220 = 220, "Service Ready";
    SERVICE_CLOSING_TRANSMISSION_CHANNEL_221 = 221, "Service Closing Transmission Channel";
    /// RFC 4954.
    AUTHENTICATION_SUCCEEDED_235 = 235, "Authentication Succeeded";
    OK_250 = 250, "OK";
    USER_NOT_LOCAL_WILL_FORWARD_251 = 251, "User Not Local, Will Forward";
    CANNOT_VRFY_USER_252 = 252, "Cannot VRFY User";

    // 3xx Positive Intermediate
    /// RFC 4954.
    SERVER_CHALLENGE_334 = 334, "Server Challenge";
    START_MAIL_INPUT_354 = 354, "Start Mail Input";

    // 4xx Transient Negative Completion
    SERVICE_NOT_AVAILABLE_421 = 421, "Service Not Available";
    /// RFC 4954.
    PASSWORD_TRANSITION_NEEDED_432 = 432, "Password Transition Needed";
    MAILBOX_BUSY_450 = 450, "Mailbox Busy";
    LOCAL_ERROR_IN_PROCESSING_451 = 451, "Local Error In Processing";
    INSUFFICIENT_SYSTEM_STORAGE_452 = 452, "Insufficient System Storage";
    /// RFC 4954.
    /// RFC 3207 also uses 454 in reply to `STARTTLS`, meaning "TLS not
    /// available due to temporary reason".
    TEMPORARY_AUTHENTICATION_FAILURE_454 = 454, "Temporary Authentication Failure";
    UNABLE_TO_ACCOMMODATE_PARAMETERS_455 = 455, "Unable To Accommodate Parameters";

    // 5xx Permanent Negative Completion
    SYNTAX_ERROR_COMMAND_UNRECOGNIZED_500 = 500, "Syntax Error, Command Unrecognized";
    SYNTAX_ERROR_IN_PARAMETERS_501 = 501, "Syntax Error In Parameters";
    COMMAND_NOT_IMPLEMENTED_502 = 502, "Command Not Implemented";
    BAD_SEQUENCE_OF_COMMANDS_503 = 503, "Bad Sequence Of Commands";
    COMMAND_PARAMETER_NOT_IMPLEMENTED_504 = 504, "Command Parameter Not Implemented";
    /// RFC 7504.
    HOST_DOES_NOT_ACCEPT_MAIL_521 = 521, "Host Does Not Accept Mail";
    /// RFC 4954.
    /// RFC 3207 also uses 530 for "Must issue a STARTTLS command first", when
    /// the server requires TLS before other commands.
    AUTHENTICATION_REQUIRED_530 = 530, "Authentication Required";
    /// RFC 4954.
    AUTHENTICATION_MECHANISM_TOO_WEAK_534 = 534, "Authentication Mechanism Too Weak";
    /// RFC 4954.
    AUTHENTICATION_CREDENTIALS_INVALID_535 = 535, "Authentication Credentials Invalid";
    /// RFC 4954.
    /// Encryption is required for the authentication mechanism the client
    /// chose, not for mail in general.
    ENCRYPTION_REQUIRED_538 = 538, "Encryption Required For Requested Authentication Mechanism";
    MAILBOX_UNAVAILABLE_550 = 550, "Mailbox Unavailable";
    USER_NOT_LOCAL_551 = 551, "User Not Local";
    EXCEEDED_STORAGE_ALLOCATION_552 = 552, "Exceeded Storage Allocation";
    MAILBOX_NAME_NOT_ALLOWED_553 = 553, "Mailbox Name Not Allowed";
    TRANSACTION_FAILED_554 = 554, "Transaction Failed";
    PARAMETERS_NOT_RECOGNIZED_555 = 555, "Parameters Not Recognized";
    /// RFC 7504.
    DOMAIN_DOES_NOT_ACCEPT_MAIL_556 = 556, "Domain Does Not Accept Mail";
}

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

    #[test]
    fn reason_phrases() {
        assert_eq!(reason_phrase(OK_250), Some("OK"));
        assert_eq!(
            reason_phrase(CANNOT_VRFY_USER_252),
            Some("Cannot VRFY User")
        );
        assert_eq!(
            reason_phrase(ENCRYPTION_REQUIRED_538),
            Some("Encryption Required For Requested Authentication Mechanism")
        );
        assert_eq!(reason_phrase(299), None);
    }
}
