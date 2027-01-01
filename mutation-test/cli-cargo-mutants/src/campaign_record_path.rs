//! What:
//!  The path join helper shared by the campaign record modules.
//! Why:
//!  Every reader and writer builds record paths with the same Node `path.join` behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { join } from 'node:path';
//! ```

/// What:
///  `Path` joins path segments with the platform separator.
///  Its sibling `PathBuf` owns joined paths,
///  which this helper immediately converts to text.
/// Why:
///  Joining an evidence or attempt directory with a fixed file name keeps separators correct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { join } from 'node:path';
/// ```
use std::path::Path;

/// What:
///  `join_path(parent: &str, child: &str) -> String` joins two path texts and owns the result.
///       `&str` borrows both inputs (sibling `String` would take ownership),
///  and `String` owns the joined path because callers keep it after the call.
/// Why:
///  Campaign files live at fixed names below evidence and attempt directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(parent, child);
/// ```
pub fn join_path(
    parent: &str,
    child: &str,
) -> String {
    // What: `Path::new(parent).join(child)` builds one path from the two borrowed texts.
    // Why:  Path joining inserts the platform separator only where needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const joined = join(parent, child);
    // ```
    let joined = Path::new(parent).join(child);
    // What: `to_string_lossy` borrows the path text, replacing invalid bytes.
    // Why:  Node paths are strings and record paths hold valid UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = String(joined);
    // ```
    let text = joined.to_string_lossy();
    // What: `into_owned` turns the borrowed path text into an owned `String`.
    // Why:  The caller keeps this path beyond the temporary `PathBuf`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text;
    // ```
    return text.into_owned();
}
