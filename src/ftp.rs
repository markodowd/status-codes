//! Descriptive FTP reply codes, for code readability.
//!
//! See:
//! - RFC 959 - <https://www.rfc-editor.org/rfc/rfc959#section-4.2>
//! - RFC 2428 - <https://www.rfc-editor.org/rfc/rfc2428> (extended passive mode)
//!
//! ```
//! use status_codes::ftp;
//!
//! assert_eq!(ftp::USER_LOGGED_IN_230, 230);
//! assert!(ftp::is_permanent_negative(ftp::FILE_UNAVAILABLE_550));
//! ```

pub use crate::reply::{
    is_permanent_negative, is_positive_completion, is_positive_intermediate,
    is_positive_preliminary, is_transient_negative,
};

// 1xx Positive Preliminary
pub const RESTART_MARKER_REPLY_110: u16 = 110;
pub const SERVICE_READY_IN_MINUTES_120: u16 = 120;
pub const DATA_CONNECTION_ALREADY_OPEN_125: u16 = 125;
pub const FILE_STATUS_OKAY_150: u16 = 150;

// 2xx Positive Completion
pub const COMMAND_OKAY_200: u16 = 200;
pub const COMMAND_SUPERFLUOUS_202: u16 = 202;
pub const SYSTEM_STATUS_211: u16 = 211;
pub const DIRECTORY_STATUS_212: u16 = 212;
pub const FILE_STATUS_213: u16 = 213;
pub const HELP_MESSAGE_214: u16 = 214;
pub const SYSTEM_TYPE_215: u16 = 215;
pub const SERVICE_READY_220: u16 = 220;
pub const SERVICE_CLOSING_CONTROL_CONNECTION_221: u16 = 221;
pub const DATA_CONNECTION_OPEN_225: u16 = 225;
pub const CLOSING_DATA_CONNECTION_226: u16 = 226;
pub const ENTERING_PASSIVE_MODE_227: u16 = 227;
/// RFC 2428.
pub const ENTERING_EXTENDED_PASSIVE_MODE_229: u16 = 229;
pub const USER_LOGGED_IN_230: u16 = 230;
pub const REQUESTED_FILE_ACTION_OKAY_250: u16 = 250;
pub const PATHNAME_CREATED_257: u16 = 257;

// 3xx Positive Intermediate
pub const USER_NAME_OKAY_NEED_PASSWORD_331: u16 = 331;
pub const NEED_ACCOUNT_FOR_LOGIN_332: u16 = 332;
pub const REQUESTED_FILE_ACTION_PENDING_350: u16 = 350;

// 4xx Transient Negative Completion
pub const SERVICE_NOT_AVAILABLE_421: u16 = 421;
pub const CANT_OPEN_DATA_CONNECTION_425: u16 = 425;
pub const CONNECTION_CLOSED_TRANSFER_ABORTED_426: u16 = 426;
pub const FILE_ACTION_NOT_TAKEN_450: u16 = 450;
pub const LOCAL_ERROR_IN_PROCESSING_451: u16 = 451;
pub const INSUFFICIENT_STORAGE_SPACE_452: u16 = 452;

// 5xx Permanent Negative Completion
pub const SYNTAX_ERROR_COMMAND_UNRECOGNIZED_500: u16 = 500;
pub const SYNTAX_ERROR_IN_PARAMETERS_501: u16 = 501;
pub const COMMAND_NOT_IMPLEMENTED_502: u16 = 502;
pub const BAD_SEQUENCE_OF_COMMANDS_503: u16 = 503;
pub const COMMAND_NOT_IMPLEMENTED_FOR_PARAMETER_504: u16 = 504;
/// RFC 2428.
pub const NETWORK_PROTOCOL_NOT_SUPPORTED_522: u16 = 522;
pub const NOT_LOGGED_IN_530: u16 = 530;
pub const NEED_ACCOUNT_FOR_STORING_FILES_532: u16 = 532;
pub const FILE_UNAVAILABLE_550: u16 = 550;
pub const PAGE_TYPE_UNKNOWN_551: u16 = 551;
pub const EXCEEDED_STORAGE_ALLOCATION_552: u16 = 552;
pub const FILE_NAME_NOT_ALLOWED_553: u16 = 553;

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
}
