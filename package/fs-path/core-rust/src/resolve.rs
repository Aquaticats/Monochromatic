//! What:
//!  Node's `path.posix.resolve` rule against an explicit working directory.
//! Why:
//!  This commit carries the tests first,
//!  so the body below is a placeholder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.resolve(workingDirectory, path);
//! ```

/// What:
///  `resolve` resolves a path against an explicit working directory.
/// Why:
///  The Node answer is not written yet in this commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(workingDirectory, path);
/// ```
pub fn resolve(
    _working_directory: &str,
    _path: &str,
) -> String {
    return String::new();
}
