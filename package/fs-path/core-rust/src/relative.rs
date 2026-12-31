//! What:
//!  Node's `path.posix.relative` rule for two paths of the same kind.
//! Why:
//!  This commit carries the tests first,
//!  so the body below is a placeholder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { posix } from 'node:path';
//! posix.relative('/a/b', '/a/b/c');
//! ```

/// What:
///  `relative` names `to` from `from`.
/// Why:
///  The Node answer is not written yet in this commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// relative(from, to);
/// ```
pub fn relative(
    _from: &str,
    _to: &str,
) -> String {
    // What: `String::new()` builds an empty placeholder answer.
    // Why:  This commit carries the failing tests before the implementation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '';
    // ```
    return String::new();
}
