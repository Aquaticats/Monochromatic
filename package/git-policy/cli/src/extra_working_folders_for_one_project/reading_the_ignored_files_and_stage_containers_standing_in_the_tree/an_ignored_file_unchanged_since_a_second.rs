//! What:
//!  Whether nothing changed one file of a worktree,
//!  or any folder above it,
//!  since the moment the add finished giving the worktree its bytes.
//! Why:
//!  A ZFS clone and an ordinary add both keep every file's change time (`ctime`):
//!  the moment its bytes,
//!  its name,
//!  its mode or its links were last changed.
//!  No program can set that time;
//!  a program can only set the modification time,
//!  and doing so moves the change time to now.
//!  So a change time before that moment says the file's own bytes are the ones the add gave,
//!  but only while no folder above it changed since that moment.
//!  Renaming a folder moves that folder's change time and no change time below it,
//!  and adding or removing a name in a folder moves both its change and modification times.
//!  A file of a moved folder keeps its old change time under either,
//!  so age alone proves nothing
//!  once a folder above the file changed:
//!  the file counts as given by the add only where the compared
//!  checkout holds the same content,
//!  which is checked before this question is asked.
//!  Folders that did not change keep the cheap age proof for their whole subtree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const asTheAddPutIt = unchangedSince(worktree, path, addMoment);
//! ```

/// Import the reading of a file's numbers.
/// What:
///  `MetadataExt` adds `ctime()`,
///  the change time in whole seconds since 1970,
///  to what `stat` answers.
/// Why:
///  The question below is asked with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { lstat } from 'node:fs/promises'; // Stats has ctime built in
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
///  The moment the add finished giving a worktree its ignored state:
///  the creation second of a ZFS clone's origin snapshot,
///  or the modification time of the record the ordinary add writes after its copy.
/// Why:
///  A file's change time is compared with it,
///  and the ordinary add's record has nanoseconds while the snapshot is given in whole seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AddMoment = { second: bigint; nanosecond: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct AddMoment {
    /// Seconds since 1970,
    /// the type `MetadataExt` answers.
    pub(crate) second: i64,
    /// Nanoseconds within that second;
    /// zero for a whole-second snapshot.
    pub(crate) nanosecond: u32,
}

/// What:
///  Whether a time stands before `moment`.
/// Why:
///  A time at the moment itself is no proof it came before the add finished,
///  so it counts as changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const before = (sec, nsec, moment) => sec < moment.second || (sec === moment.second && nsec < moment.nanosecond);
/// ```
fn before(
    second: i64,
    nanosecond: i64,
    moment: AddMoment,
) -> bool {
    return second < moment.second
        || (second == moment.second && nanosecond < i64::from(moment.nanosecond));
}

/// What:
///  Whether `inside`,
///  a path below `worktree`,
///  kept its own change time before `moment`
///  and no folder between the two changed after it.
/// Why:
///  A file whose change time is not before `moment` was written or renamed after the add,
///  so it keeps the worktree.
///  A folder whose change time is not before `moment` was renamed,
///  had its mode changed,
///  or gained or lost a name after the add,
///  and any of those can leave an old file at another path,
///  so age alone proves nothing below it and it keeps the worktree.
///  Any question the filesystem does not answer is `false`,
///  which keeps the worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unchangedSince(worktree: string, inside: string, moment: AddMoment): boolean
/// ```
pub(crate) fn unchanged_since(
    worktree: &Path,
    inside: &Path,
    moment: AddMoment,
) -> bool {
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
        // What: `symlink_metadata` is `lstat`; `let Ok(entry) = .. else` takes the answer out or leaves at once.
        // Why:  a link is dated itself, never what it points at.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let entry; try { entry = await lstat(path); } catch { return false; }
        // ```
        let Ok(entry) = std::fs::symlink_metadata(path) else {
            return false;
        };
        // A changed file or folder above it may have put an older file here, so age alone proves nothing.
        if !before(entry.ctime(), entry.ctime_nsec(), moment) {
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
