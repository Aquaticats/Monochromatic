//! What:
//!  Node's `path.posix.join` rule over text parts and over byte parts.
//! Why:
//!  This commit carries the tests first,
//!  so the bodies below are placeholders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.join(...parts);
//! ```

/// What:
///  `join` concatenates text parts.
/// Why:
///  The Node answer is not written yet in this commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(parts);
/// ```
pub fn join(_parts: &[&str]) -> String {
    return String::new();
}

/// What:
///  `join_bytes` concatenates byte parts.
/// Why:
///  The Node answer is not written yet in this commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// joinBytes(parts);
/// ```
pub fn join_bytes(_parts: &[&[u8]]) -> Vec<u8> {
    return Vec::new();
}
