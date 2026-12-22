//! Content digests of the bytes used in container image tags.
//!
//! The wrapper already uses the published sha2 crate for Git checksums.
//! Reuse its digest and lowercase byte encoding for the captured Node tags.

use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::{
    sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256,
    text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes,
};

/// Hexadecimal digest of the exact bytes passed to the image builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createHash('sha256').update(input).digest('hex');
/// ```
pub fn sha256_hex(input: &[u8]) -> String {
    return hexadecimal_of_bytes(&sha256(input));
}
