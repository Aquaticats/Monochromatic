//! What:
//!  Node's `path.posix.basename` rule.
//!  Trailing slashes are dropped,
//!  and only a slash separates a folder from its last component.
//! Why:
//!  Rust's `Path::file_name` answers nothing for `..`,
//!  keeps a trailing slash out of the answer,
//!  and splits on the platform separator rather than on `/`.
//!  Callers reproducing `node:path`'s `basename` ask this crate instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.basename(path);
//! ```

/// What:
///  Take the last component of `path` as `path.posix.basename` does.
///  Trailing slashes are dropped first,
///  and a path that is empty or only slashes answers empty text.
///  `.` and `..` are names,
///  and a backslash is an ordinary character.
/// Why:
///  One definition keeps Node's answer for a trailing slash,
///  a root and a lone `.` or `..`,
///  rather than Rust's platform-dependent `Path::file_name`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// posix.basename('/a/b/'); // 'b'
/// posix.basename('/'); // ''
/// ```
pub fn basename(path: &str) -> &str {
    let without_trailing_slashes: &str = path.trim_end_matches('/');
    if without_trailing_slashes.is_empty() {
        return "";
    }
    return match without_trailing_slashes.rsplit_once('/') {
        Some((_folder, name)) => name,
        None => without_trailing_slashes,
    };
}
