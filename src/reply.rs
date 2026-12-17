//! Reply-code categories shared by FTP (RFC 959) and SMTP (RFC 5321).
//!
//! Both protocols use the same meaning for the first digit of a reply code.

/// Returns `true` if `code` is a 1xx positive preliminary reply: the action
/// has started and another reply will follow.
pub const fn is_positive_preliminary(code: u16) -> bool {
    code >= 100 && code <= 199
}

/// Returns `true` if `code` is a 2xx positive completion reply: the action
/// completed successfully.
pub const fn is_positive_completion(code: u16) -> bool {
    code >= 200 && code <= 299
}

/// Returns `true` if `code` is a 3xx positive intermediate reply: the command
/// was accepted, but more information is needed.
pub const fn is_positive_intermediate(code: u16) -> bool {
    code >= 300 && code <= 399
}

/// Returns `true` if `code` is a 4xx transient negative reply: the action
/// failed, but may succeed if retried.
pub const fn is_transient_negative(code: u16) -> bool {
    code >= 400 && code <= 499
}

/// Returns `true` if `code` is a 5xx permanent negative reply: the action
/// failed and should not be retried as-is.
pub const fn is_permanent_negative(code: u16) -> bool {
    code >= 500 && code <= 599
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories() {
        assert!(is_positive_preliminary(150));
        assert!(is_positive_completion(250));
        assert!(is_positive_intermediate(354));
        assert!(is_transient_negative(421));
        assert!(is_permanent_negative(550));

        assert!(!is_positive_preliminary(99));
        assert!(!is_positive_completion(300));
        assert!(!is_permanent_negative(600));
    }
}
