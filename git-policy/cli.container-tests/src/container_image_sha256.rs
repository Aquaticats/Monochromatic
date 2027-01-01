//! Content digests of the bytes used in container image tags.
//!
//! The wrapper already uses the published sha2 crate for Git checksums.
//! Reuse its digest and lowercase byte encoding for the captured Node tags.

/// Import the wrapper's SHA-256 and hexadecimal helpers.
///
/// What:
///     `sha256` hashes bytes with the published sha2 crate the wrapper already uses for Git checksums,
///     and `hexadecimal_of_bytes` writes bytes as lowercase hex text;
///     their sibling `sha1` is the other digest that module computes.
/// Why:
///     the captured image tags must be the exact lowercase hex digests Node produced,
///     so one helper pair covers them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createHash } from 'node:crypto';
/// ```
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
