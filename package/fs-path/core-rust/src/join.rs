//! What:
//!  Node's `path.posix.join` rule,
//!  on bytes and on text.
//! Why:
//!  `join` skips empty parts,
//!  puts one slash between the others and folds the result.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.join(...parts);
//! ```

/// The fold that a joined path goes through.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalizeBytes } from './normalize.ts';
/// ```
use crate::normalize::normalize_bytes;

/// What:
///  Join parts given as bytes as `path.posix.join` joins text.
/// Why:
///  A name on Linux need not be UTF-8,
///  and every byte of it is kept.
///  No part at all,
///  or only empty ones,
///  give the empty path,
///  which folds to `.` as Node answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node refuses a Buffer here with ERR_INVALID_ARG_TYPE.
/// posix.join(...parts);
/// ```
pub fn join_bytes(parts: &[&[u8]]) -> Vec<u8> {
    let mut joined: Vec<u8> = Vec::new();
    for part in parts {
        if part.is_empty() {
            continue;
        }
        if !joined.is_empty() {
            joined.push(b'/');
        }
        joined.extend_from_slice(part);
    }
    return normalize_bytes(joined.as_slice());
}

/// What:
///  Join parts given as text as `path.posix.join` does.
/// Why:
///  Joining and folding valid text at slashes gives valid text again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// posix.join('/logs', '../x');
/// ```
pub fn join(parts: &[&str]) -> String {
    let mut bytes: Vec<&[u8]> = Vec::with_capacity(parts.len());
    for part in parts {
        bytes.push(part.as_bytes());
    }
    return String::from_utf8_lossy(join_bytes(bytes.as_slice()).as_slice()).into_owned();
}
