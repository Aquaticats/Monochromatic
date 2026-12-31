//! What:
//!  Node's `path.posix.join` rule over text parts and over byte parts.
//!  Empty parts are skipped,
//!  the rest are joined with one `/`,
//!  and the result runs this crate's normalize rule.
//! Why:
//!  The TypeScript helpers build paths with `node:path.join`,
//!  and `path.join` skips empty arguments and answers `.` when every part is empty.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.join(...parts);
//! ```

/// What:
///  `normalize` folds the joined text path after the parts are concatenated.
/// Why:
///  Node's `join` runs the same normalization as `path.posix.normalize`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { normalize } from './normalize.ts';
/// ```
use crate::normalize::normalize;

/// What:
///  `normalize_bytes` folds the joined byte path after the parts are concatenated.
/// Why:
///  A byte caller's joined path runs the same rule without converting bytes to text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no byte-path form: it refuses a Buffer.
/// ```
use crate::normalize::normalize_bytes;

/// What:
///  `join` concatenates text parts with `/` and normalizes the result as Node's `path.posix.join` does.
///  Empty parts are skipped and an all-empty call answers `.`.
/// Why:
///  Callers that assemble a path from segments must get Node's answer,
///  including its trailing slash and its handling of `.` and `..`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { posix } from 'node:path';
/// posix.join('/logs', '../x');
/// ```
pub fn join(parts: &[&str]) -> String {
    // What: `joined: Option<String>` holds the concatenated text once a non-empty part appears.
    // Why:  `None` until a part is seen lets an all-empty call answer `.`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let joined: string | undefined;
    // ```
    let mut joined: Option<String> = None;
    for part in parts {
        if part.is_empty() {
            continue;
        }
        // What: `joined.as_mut()` borrows the accumulated text mutably when it exists.
        // Why:  A following part appends a slash and its text to the same buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (joined !== undefined) { joined += '/' + part; }
        // ```
        match joined.as_mut() {
            // What: `Some(text)` binds the mutable text when a part was already kept.
            // Why:  Node puts one slash between two parts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // joined += `/${part}`;
            // ```
            Some(text) => {
                text.push('/');
                text.push_str(part);
            }
            // What: `None` means this is the first non-empty part.
            // Why:  The first part starts the text with no leading slash of its own.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // joined = part;
            // ```
            None => {
                // What: `String::from(*part)` copies the borrowed part into an owned string.
                // Why:  The accumulator owns its bytes while the parts are borrowed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // joined = String(part);
                // ```
                joined = Some(String::from(*part));
            }
        }
    }
    // What: `let Some(combined) = joined else { ... }` binds the present accumulator or runs the empty fallback.
    // Why:  An all-empty call has no text to normalize and answers `.`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (joined === undefined) return '.';
    // ```
    let Some(combined) = joined else {
        return String::from(".");
    };
    // What: `combined.as_str()` borrows the accumulated text for normalize.
    // Why:  Node's join normalizes the concatenation before answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return posix.normalize(joined);
    // ```
    return normalize(combined.as_str());
}

/// What:
///  `join_bytes` concatenates byte parts with `/` and normalizes the result as Node's `path.posix.join` does.
///  Empty parts are skipped and an all-empty call answers `.`.
/// Why:
///  A caller holding paths as bytes joins them without converting bytes that are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node refuses a Buffer with ERR_INVALID_ARG_TYPE,
/// // and for text its join skips empty parts and joins with one slash.
/// posix.join(...parts);
/// ```
pub fn join_bytes(parts: &[&[u8]]) -> Vec<u8> {
    // What: `joined: Option<Vec<u8>>` holds the concatenated bytes once a non-empty part appears.
    // Why:  `None` until a part is seen lets an all-empty call answer `.`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let joined: Buffer | undefined;
    // ```
    let mut joined: Option<Vec<u8>> = None;
    for part in parts {
        if part.is_empty() {
            continue;
        }
        // What: `joined.as_mut()` borrows the accumulated bytes mutably when they exist.
        // Why:  A following part appends a slash byte and its bytes to the same buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (joined !== undefined) { joined = Buffer.concat([joined, Buffer.from('/'), part]); }
        // ```
        match joined.as_mut() {
            // What: `Some(text)` binds the mutable byte vector when a part was already kept.
            // Why:  Node puts one slash between two parts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // text.push(47);
            // text.set(part, text.length);
            // ```
            Some(text) => {
                // What: `text.push(b'/')` writes one separator byte.
                // Why:  Two parts are separated by exactly one slash.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // text.push(47);
                // ```
                text.push(b'/');
                // What: `text.extend_from_slice(part)` copies the part's bytes after the slash.
                // Why:  Every byte of the part is kept as given.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // text.set(part, text.length);
                // ```
                text.extend_from_slice(part);
            }
            // What: `None` means this is the first non-empty part.
            // Why:  The first part starts the buffer with no leading slash of its own.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // joined = Buffer.from(part);
            // ```
            None => {
                // What: `part.to_vec()` copies the borrowed byte slice into an owned `Vec<u8>`.
                // Why:  The accumulator owns its bytes while the parts are borrowed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // joined = Buffer.from(part);
                // ```
                joined = Some(part.to_vec());
            }
        }
    }
    // What: `let Some(combined) = joined else { ... }` binds the present accumulator or runs the empty fallback.
    // Why:  An all-empty call has no bytes to normalize and answers `.`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (joined === undefined) return Buffer.from('.');
    // ```
    let Some(combined) = joined else {
        return b".".to_vec();
    };
    // What: `combined.as_slice()` borrows the accumulated bytes for normalize_bytes.
    // Why:  Node's join normalizes the concatenation before answering.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return normalizeBytes(joined);
    // ```
    return normalize_bytes(combined.as_slice());
}
