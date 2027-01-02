//! What:
//!     The lower-case SHA-256 hexadecimal text of one text.
//! Why:
//!     Worktree paths and shortened `--name` values are digested with it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { createHash } from 'node:crypto';
//! ```

/// Import SHA-256 and the trait that starts one digest.
use sha2::{
    Digest,
    Sha256,
};

/// What:
///     `fn sha256_hex(text: &str) -> String` hashes the UTF-8 bytes and answers lower-case hexadecimal digits.
/// Why:
///     Today's program hashes with Node's `createHash('sha256').update(text).digest('hex')`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sha256Hex = (text: string) => createHash('sha256').update(text).digest('hex');
/// ```
pub(super) fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest.as_slice() {
        out.push_str(format!("{byte:02x}").as_str());
    }
    return out;
}
