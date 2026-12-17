//! Descriptive FTP reply codes, for code readability.
//!
//! See:
//! - RFC 959 - <https://www.rfc-editor.org/rfc/rfc959#section-4.2>
//! - RFC 2428 - <https://www.rfc-editor.org/rfc/rfc2428> (extended passive mode)
//! - RFC 2228 - <https://www.rfc-editor.org/rfc/rfc2228#section-5> (security
//!   extensions, used by FTPS: RFC 4217)
//!
//! ```
//! use status_codes::ftp;
//!
//! assert_eq!(ftp::USER_LOGGED_IN_230, 230);
//! assert_eq!(ftp::reason_phrase(ftp::USER_LOGGED_IN_230), Some("User Logged In"));
//! assert!(ftp::is_permanent_negative(ftp::FILE_UNAVAILABLE_550));
//! assert!(ftp::is_protected(ftp::INTEGRITY_PROTECTED_REPLY_631));
//! ```

pub use crate::reply::{
    is_permanent_negative, is_positive_completion, is_positive_intermediate,
    is_positive_preliminary, is_transient_negative,
};

/// Returns `true` if `code` is a 6xx protected reply (RFC 2228): the reply's
/// text is a base64-encoded message protected by the security mechanism.
pub const fn is_protected(code: u16) -> bool {
    code >= 600 && code <= 699
}

status_codes! {
    // 1xx Positive Preliminary
    RESTART_MARKER_REPLY_110 = 110, "Restart Marker Reply";
    SERVICE_READY_IN_MINUTES_120 = 120, "Service Ready In Minutes";
    DATA_CONNECTION_ALREADY_OPEN_125 = 125, "Data Connection Already Open";
    FILE_STATUS_OKAY_150 = 150, "File Status Okay";

    // 2xx Positive Completion
    COMMAND_OKAY_200 = 200, "Command Okay";
    COMMAND_SUPERFLUOUS_202 = 202, "Command Superfluous";
    SYSTEM_STATUS_211 = 211, "System Status";
    DIRECTORY_STATUS_212 = 212, "Directory Status";
    FILE_STATUS_213 = 213, "File Status";
    HELP_MESSAGE_214 = 214, "Help Message";
    SYSTEM_TYPE_215 = 215, "System Type";
    SERVICE_READY_220 = 220, "Service Ready";
    SERVICE_CLOSING_CONTROL_CONNECTION_221 = 221, "Service Closing Control Connection";
    DATA_CONNECTION_OPEN_225 = 225, "Data Connection Open";
    CLOSING_DATA_CONNECTION_226 = 226, "Closing Data Connection";
    ENTERING_PASSIVE_MODE_227 = 227, "Entering Passive Mode";
    /// RFC 2428.
    ENTERING_EXTENDED_PASSIVE_MODE_229 = 229, "Entering Extended Passive Mode";
    USER_LOGGED_IN_230 = 230, "User Logged In";
    /// RFC 2228.
    USER_LOGGED_IN_AUTHORIZED_232 = 232, "User Logged In, Authorized By Security Data Exchange";
    /// RFC 2228. Sent after a successful `AUTH` command, for example
    /// `AUTH TLS` in FTPS.
    SECURITY_DATA_EXCHANGE_COMPLETE_234 = 234, "Security Data Exchange Complete";
    /// RFC 2228. Like 234, but may include security data (`ADAT=...`).
    SECURITY_DATA_EXCHANGE_SUCCESSFUL_235 = 235, "Security Data Exchange Successful";
    REQUESTED_FILE_ACTION_OKAY_250 = 250, "Requested File Action Okay";
    PATHNAME_CREATED_257 = 257, "Pathname Created";

    // 3xx Positive Intermediate
    USER_NAME_OKAY_NEED_PASSWORD_331 = 331, "User Name Okay, Need Password";
    NEED_ACCOUNT_FOR_LOGIN_332 = 332, "Need Account For Login";
    /// RFC 2228. The security mechanism is accepted; the reply may include
    /// security data for the client's next command.
    SECURITY_MECHANISM_OK_334 = 334, "Security Mechanism OK";
    /// RFC 2228. The security data is accepted, and more is needed.
    SECURITY_DATA_ACCEPTABLE_335 = 335, "Security Data Acceptable, More Required";
    /// RFC 2228. The reply includes a challenge for the user.
    USER_NAME_OKAY_NEED_PASSWORD_CHALLENGE_336 = 336, "User Name Okay, Need Password With Challenge";
    REQUESTED_FILE_ACTION_PENDING_350 = 350, "Requested File Action Pending";

    // 4xx Transient Negative Completion
    SERVICE_NOT_AVAILABLE_421 = 421, "Service Not Available";
    CANT_OPEN_DATA_CONNECTION_425 = 425, "Can't Open Data Connection";
    CONNECTION_CLOSED_TRANSFER_ABORTED_426 = 426, "Connection Closed, Transfer Aborted";
    /// RFC 2228.
    NEED_UNAVAILABLE_SECURITY_RESOURCE_431 = 431, "Need Some Unavailable Resource To Process Security";
    FILE_ACTION_NOT_TAKEN_450 = 450, "File Action Not Taken";
    LOCAL_ERROR_IN_PROCESSING_451 = 451, "Local Error In Processing";
    INSUFFICIENT_STORAGE_SPACE_452 = 452, "Insufficient Storage Space";

    // 5xx Permanent Negative Completion
    SYNTAX_ERROR_COMMAND_UNRECOGNIZED_500 = 500, "Syntax Error, Command Unrecognized";
    SYNTAX_ERROR_IN_PARAMETERS_501 = 501, "Syntax Error In Parameters";
    COMMAND_NOT_IMPLEMENTED_502 = 502, "Command Not Implemented";
    BAD_SEQUENCE_OF_COMMANDS_503 = 503, "Bad Sequence Of Commands";
    COMMAND_NOT_IMPLEMENTED_FOR_PARAMETER_504 = 504, "Command Not Implemented For Parameter";
    /// RFC 2428.
    NETWORK_PROTOCOL_NOT_SUPPORTED_522 = 522, "Network Protocol Not Supported";
    NOT_LOGGED_IN_530 = 530, "Not Logged In";
    NEED_ACCOUNT_FOR_STORING_FILES_532 = 532, "Need Account For Storing Files";
    /// RFC 2228.
    COMMAND_PROTECTION_LEVEL_DENIED_533 = 533, "Command Protection Level Denied For Policy Reasons";
    /// RFC 2228.
    REQUEST_DENIED_FOR_POLICY_REASONS_534 = 534, "Request Denied For Policy Reasons";
    /// RFC 2228. For example a failed hash or sequence check.
    FAILED_SECURITY_CHECK_535 = 535, "Failed Security Check";
    /// RFC 2228.
    PROT_LEVEL_NOT_SUPPORTED_536 = 536, "Requested PROT Level Not Supported By Mechanism";
    /// RFC 2228.
    COMMAND_PROTECTION_LEVEL_NOT_SUPPORTED_537 = 537, "Command Protection Level Not Supported By Security Mechanism";
    FILE_UNAVAILABLE_550 = 550, "File Unavailable";
    PAGE_TYPE_UNKNOWN_551 = 551, "Page Type Unknown";
    EXCEEDED_STORAGE_ALLOCATION_552 = 552, "Exceeded Storage Allocation";
    FILE_NAME_NOT_ALLOWED_553 = 553, "File Name Not Allowed";

    // 6xx Protected Reply (RFC 2228)
    /// RFC 2228. The text is an integrity-protected reply.
    INTEGRITY_PROTECTED_REPLY_631 = 631, "Integrity Protected Reply";
    /// RFC 2228. The text is a confidentiality- and integrity-protected reply.
    CONFIDENTIALITY_AND_INTEGRITY_PROTECTED_REPLY_632 = 632, "Confidentiality And Integrity Protected Reply";
    /// RFC 2228. The text is a confidentiality-protected reply.
    CONFIDENTIALITY_PROTECTED_REPLY_633 = 633, "Confidentiality Protected Reply";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(SERVICE_READY_220, 220);
        assert_eq!(USER_NAME_OKAY_NEED_PASSWORD_331, 331);
        assert_eq!(FILE_NAME_NOT_ALLOWED_553, 553);
    }

    #[test]
    fn categories() {
        assert!(is_positive_preliminary(FILE_STATUS_OKAY_150));
        assert!(is_positive_completion(USER_LOGGED_IN_230));
        assert!(is_positive_intermediate(USER_NAME_OKAY_NEED_PASSWORD_331));
        assert!(is_transient_negative(CANT_OPEN_DATA_CONNECTION_425));
        assert!(is_permanent_negative(NOT_LOGGED_IN_530));
    }

    #[test]
    fn reason_phrases() {
        assert_eq!(reason_phrase(USER_LOGGED_IN_230), Some("User Logged In"));
        assert_eq!(
            reason_phrase(CANT_OPEN_DATA_CONNECTION_425),
            Some("Can't Open Data Connection")
        );
        assert_eq!(reason_phrase(299), None);
    }

    #[test]
    fn security_extensions() {
        assert_eq!(SECURITY_DATA_EXCHANGE_COMPLETE_234, 234);
        assert_eq!(SECURITY_MECHANISM_OK_334, 334);
        assert_eq!(NEED_UNAVAILABLE_SECURITY_RESOURCE_431, 431);
        assert_eq!(COMMAND_PROTECTION_LEVEL_NOT_SUPPORTED_537, 537);
        assert_eq!(CONFIDENTIALITY_PROTECTED_REPLY_633, 633);

        assert!(is_positive_completion(SECURITY_DATA_EXCHANGE_COMPLETE_234));
        assert!(is_positive_intermediate(SECURITY_DATA_ACCEPTABLE_335));
        assert!(is_transient_negative(
            NEED_UNAVAILABLE_SECURITY_RESOURCE_431
        ));
        assert!(is_permanent_negative(FAILED_SECURITY_CHECK_535));

        assert!(is_protected(INTEGRITY_PROTECTED_REPLY_631));
        assert!(is_protected(CONFIDENTIALITY_PROTECTED_REPLY_633));
        assert!(!is_protected(599));
        assert!(!is_protected(700));
        assert!(!is_permanent_negative(INTEGRITY_PROTECTED_REPLY_631));

        assert_eq!(
            reason_phrase(SECURITY_DATA_EXCHANGE_COMPLETE_234),
            Some("Security Data Exchange Complete")
        );
        assert_eq!(
            reason_phrase(PROT_LEVEL_NOT_SUPPORTED_536),
            Some("Requested PROT Level Not Supported By Mechanism")
        );
        assert_eq!(reason_phrase(630), None);
    }
}
