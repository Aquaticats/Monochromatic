//! What:
//! Gives the folder in which this program keeps what it has to remember between two runs.
//! Why:
//! The standard for these folders has one for what a program remembers,
//! apart from what a person configures,
//! and every part that writes such a thing has to find the same one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function folderForRememberedThings(): string | undefined;
//! ```

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow;
/// its sibling `Path` is only lent.
/// Why:
/// The folder is put together here and handed to the caller to keep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
/// The folder of this program under `XDG_STATE_HOME`,
/// else under `.local/state` in the home folder,
/// or `None` for a process that has neither.
/// `Option<PathBuf>` is "a path or nothing".
/// Why:
/// Without a place to remember anything,
/// each caller decides what that costs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderForRememberedThings(): string | undefined
/// ```
pub fn folder_for_remembered_things() -> Option<PathBuf> {
    // What:
    // `var_os` gives a variable or `None`,
    // `filter` turns an empty one into `None` as well,
    // and `or_else` tries the next way when there is `None`.
    // The `?` ends the function with `None` when that fails too.
    // Why:
    // The standard says that an empty variable counts as not set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = process.env.XDG_STATE_HOME || (home && join(home, '.local', 'state'));
    // ```
    let state: PathBuf = std::env::var_os("XDG_STATE_HOME")
        .filter(|value| return !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            let home = std::env::var_os("HOME")?;
            return Some(PathBuf::from(home).join(".local").join("state"));
        })?;
    // `Some(..)` marks the folder as present.
    return Some(state.join("monochromatic-dev").join("before-enter"));
}
