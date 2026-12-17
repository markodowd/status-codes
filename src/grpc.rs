//! Descriptive gRPC status codes, for code readability.
//!
//! gRPC status codes are a fixed list from 0 to 16 with no ranges, so this
//! module has no range checks. The specification names each code in upper
//! case, such as `INVALID_ARGUMENT`; the reason phrases are the same names in
//! Title Case, such as "Invalid Argument".
//!
//! Like the rest of this crate, codes are `u16`. gRPC libraries usually use
//! `i32`, so convert with `i32::from(grpc::NOT_FOUND_5)`.
//!
//! See:
//! - gRPC status codes - <https://grpc.github.io/grpc/core/md_doc_statuscodes.html>
//! - `google.rpc.Code` - <https://github.com/googleapis/googleapis/blob/master/google/rpc/code.proto>
//!
//! ```
//! use status_codes::grpc;
//!
//! assert_eq!(grpc::NOT_FOUND_5, 5);
//! assert_eq!(grpc::reason_phrase(grpc::NOT_FOUND_5), Some("Not Found"));
//! assert_eq!(i32::from(grpc::UNAVAILABLE_14), 14);
//! ```

status_codes! {
    /// Not an error; returned on success.
    OK_0 = 0, "OK";
    /// The operation was cancelled, typically by the caller.
    CANCELLED_1 = 1, "Cancelled";
    /// Unknown error, for example a status from an error space this process
    /// doesn't know, or an error raised by an API without enough detail.
    UNKNOWN_2 = 2, "Unknown";
    /// The client specified an invalid argument, whatever the state of the
    /// system. Compare [`FAILED_PRECONDITION_9`] and [`OUT_OF_RANGE_11`].
    INVALID_ARGUMENT_3 = 3, "Invalid Argument";
    /// The deadline expired before the operation could complete. For
    /// operations that change state, the operation may still have completed.
    DEADLINE_EXCEEDED_4 = 4, "Deadline Exceeded";
    /// Some requested entity, such as a file or directory, was not found.
    NOT_FOUND_5 = 5, "Not Found";
    /// The entity the client tried to create already exists.
    ALREADY_EXISTS_6 = 6, "Already Exists";
    /// The caller doesn't have permission for the operation. Not used when a
    /// resource is exhausted ([`RESOURCE_EXHAUSTED_8`]) or the caller can't be
    /// identified ([`UNAUTHENTICATED_16`]).
    PERMISSION_DENIED_7 = 7, "Permission Denied";
    /// Some resource has been exhausted, such as a per-user quota or disk
    /// space.
    RESOURCE_EXHAUSTED_8 = 8, "Resource Exhausted";
    /// The system is not in the state the operation requires, for example a
    /// directory to delete is not empty.
    FAILED_PRECONDITION_9 = 9, "Failed Precondition";
    /// The operation was aborted, typically because of a concurrency issue
    /// such as a transaction abort.
    ABORTED_10 = 10, "Aborted";
    /// The operation was attempted past the valid range, such as reading past
    /// the end of a file. Unlike [`INVALID_ARGUMENT_3`], it may succeed if the
    /// system state changes.
    OUT_OF_RANGE_11 = 11, "Out Of Range";
    /// The operation is not implemented, supported or enabled in this
    /// service.
    UNIMPLEMENTED_12 = 12, "Unimplemented";
    /// Internal error: an invariant the system expects has been broken.
    INTERNAL_13 = 13, "Internal";
    /// The service is currently unavailable. Usually transient, and can be
    /// retried with backoff, though retrying non-idempotent operations is not
    /// always safe.
    UNAVAILABLE_14 = 14, "Unavailable";
    /// Unrecoverable data loss or corruption.
    DATA_LOSS_15 = 15, "Data Loss";
    /// The request doesn't have valid authentication credentials.
    UNAUTHENTICATED_16 = 16, "Unauthenticated";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values() {
        assert_eq!(OK_0, 0);
        assert_eq!(NOT_FOUND_5, 5);
        assert_eq!(UNAUTHENTICATED_16, 16);
    }

    #[test]
    fn codes_are_0_to_16() {
        assert_eq!(CODES.len(), 17);
        for (expected, &code) in (0..=16).zip(CODES) {
            assert_eq!(code, expected);
        }
    }

    #[test]
    fn reason_phrases() {
        assert_eq!(reason_phrase(OK_0), Some("OK"));
        assert_eq!(reason_phrase(INVALID_ARGUMENT_3), Some("Invalid Argument"));
        assert_eq!(reason_phrase(OUT_OF_RANGE_11), Some("Out Of Range"));
        assert_eq!(reason_phrase(17), None);
    }
}
