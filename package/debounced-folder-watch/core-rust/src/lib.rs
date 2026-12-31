//! A folder watcher that reports a burst of changes as one:
//! the paths that changed,
//! or "everything" when it cannot say.
//!
//! The files of this crate,
//! each using only those listed before it:
//! `change_set.rs` (what changed,
//! and what is left out),
//! `watch.rs` (the watcher and its two threads),
//! this file (the names handed on).

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import what changed.
/// What:
///     `mod change_set;` declares a child module that lives in `change_set.rs`,
///     and `pub use` hands names of it on to users of this module.
/// Why:
///     A caller reads each report,
/// and gives the questions that say which folders are ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Change, DirtyPaths, IgnoredFolders, liesInAFolderBelow, MAX_DIRTY_PATHS } from "./change_set";
/// ```
mod change_set;
/// What the module hands on.
pub use change_set::{
    Change,
    DirtyPaths,
    IgnoredFolders,
    MAX_DIRTY_PATHS,
    lies_in_a_folder_below,
};

/// Import the watcher.
/// What:
///     `mod watch;` declares a child module that lives in `watch.rs`.
/// Why:
///     A caller makes one and points it at a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FolderWatcher } from "./watch";
/// ```
mod watch;
/// What the module hands on.
pub use watch::FolderWatcher;
/// What a program's own walk tells the watcher (`src/as_read.rs`).
mod as_read;
/// What the module hands on to a walk.
pub use as_read::KnownFolders;

/// Where the tests make their folders:
/// in the build folder,
/// never the system's temporary folder.
#[cfg(test)]
mod test_scratch;
