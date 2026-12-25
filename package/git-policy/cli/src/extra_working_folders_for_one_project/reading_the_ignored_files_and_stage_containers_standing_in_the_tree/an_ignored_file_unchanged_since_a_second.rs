//! What:
//!  Whether nothing changed one file of a worktree,
//!  or moved a folder above it,
//!  since a given second.
//! Why:
//!  A ZFS clone keeps every file's change time (`ctime`):
//!  the moment its bytes,
//!  its name,
//!  its mode or its links were last changed.
//!  No program can set that time;
//!  a program can only set the modification time,
//!  and doing so moves the change time to now.
//!  So a change time before the second the add's snapshot was taken says the file is as the add put it there.
//!  Renaming a folder moves that folder's change time and no change time below it,
//!  so every folder between the worktree and the file is asked too.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const asTheAddPutIt = unchangedSince(worktree, path, snapshotSecond);
//! ```

/// Import the reading of a file's numbers.
/// What:
///  `MetadataExt` adds `dev()` (which filesystem holds the file)
///  and `ctime()` (its change time in whole seconds since 1970) to what `stat` answers.
/// Why:
///  Both questions below are asked with them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat } from 'node:fs/promises'; // Stats has dev and ctime built in
/// ```
use std::os::unix::fs::MetadataExt as _;
/// Import the borrowed path type.
/// What:
///  `Path` is a view of a filesystem path somebody else owns.
/// Why:
///  Both paths here are only read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
///  Whether `inside`,
///  a path below `worktree`,
///  and every folder between the two have a change time before `second`
///  and stand on the worktree's own filesystem.
///  `second` is an `i64` (a signed 64-bit whole number),
///  not `u64`,
///  because `ctime()` answers that type.
/// Why:
///  A time within `second` itself does not say whether the change came before or after the snapshot,
///  so it counts as changed.
///  Another filesystem mounted inside the worktree has change times that say nothing about this clone.
///  Any question the filesystem does not answer is `false`,
///  which keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unchangedSince(worktree: string, inside: string, second: number): boolean
/// ```
pub(crate) fn unchanged_since(
    worktree: &Path,
    inside: &Path,
    second: i64,
) -> bool {
    // What: `symlink_metadata` is `lstat`; `let Ok(root) = .. else` takes the answer out or leaves at once.
    // Why:  the worktree's own filesystem number is what every file below it has to share.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let root; try { root = await lstat(worktree); } catch { return false; }
    // ```
    let Ok(root) = std::fs::symlink_metadata(worktree) else {
        return false;
    };
    // What: `ancestors()` walks the path itself and then each folder above it.
    // Why:  the walk ends at the worktree, whose own change time moves with every new name at its top
    //       and which nobody can rename from inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let path = inside; path !== worktree; path = dirname(path)) { ... }
    // ```
    for path in inside.ancestors() {
        if path == worktree {
            return true;
        }
        // The same question for this file or folder.
        let Ok(entry) = std::fs::symlink_metadata(path) else {
            return false;
        };
        if entry.dev() != root.dev() || entry.ctime() >= second {
            return false;
        }
    }
    // The walk never met the worktree, so the path does not lie inside it.
    return false;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "an_ignored_file_unchanged_since_a_second_tests.rs"]
mod tests;
