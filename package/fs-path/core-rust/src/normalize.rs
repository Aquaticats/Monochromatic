//! What:
//!  Node's `path.posix.normalize` rule over text and over bytes.
//! Why:
//!  This commit carries the tests first,
//!  so the bodies below are placeholders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.normalize(path);
//! ```

/// What:
///  `normalize_bytes` folds one byte path.
/// Why:
///  The Node answer is not written yet in this commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeBytes(path);
/// ```
pub fn normalize_bytes(path: &[u8]) -> Vec<u8> {
    return path.to_vec();
}

/// What:
///  `normalize` folds one text path.
/// Why:
///  The Node answer is not written yet in this commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalize(path);
/// ```
pub fn normalize(path: &str) -> String {
    return path.to_owned();
}
