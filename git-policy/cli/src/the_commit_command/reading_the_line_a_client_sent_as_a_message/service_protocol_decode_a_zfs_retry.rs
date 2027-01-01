//! What:
//! Reads the request to retry a ZFS property write.
//! Why:
//! The message identifies the private claim.
//! The server checks the live claim and the dataset again before acting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { gitDir, attempt, claim } = decodeRetry(value);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records as path_bytes;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    ClientMessage,
    MAX_ID_BYTES,
    field,
};
use serde_json::Value;

/// What:
/// Reject a relative Git directory,
/// an invalid attempt or an empty claim.
/// Why:
/// No path from the wire should reach the record lookup as a directory traversal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!absolute(gitDir) || !digitsAndDots(attempt) || !claim) throw invalidRequest();
/// ```
pub(super) fn decode_retry(value: &Value) -> Result<ClientMessage, String> {
    let git_dir = path_bytes::read_field(value, "gitDir")?;
    let attempt = field(value, "attempt")?;
    let claim = field(value, "claim")?;
    let mut attempt_is_number: bool = true;
    for byte in attempt.bytes() {
        if !(byte.is_ascii_digit() || byte == b'.') {
            attempt_is_number = false;
            break;
        }
    }
    if !git_dir.is_absolute()
        || git_dir.to_string_lossy().contains('\0')
        || attempt.is_empty()
        || attempt.len() > MAX_ID_BYTES
        || !attempt_is_number
        || claim.is_empty()
        || claim.contains('\0')
    {
        return Err(String::from(
            "the ZFS retry needs an absolute Git directory, a numbered attempt and its private claim",
        ));
    }
    return Ok(ClientMessage::RetryZfs {
        git_dir,
        attempt: attempt.to_string(),
        claim: claim.to_string(),
    });
}
