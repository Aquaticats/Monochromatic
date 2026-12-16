//! What:
//! The newest write among a tree's own directories:
//! its root,
//! the profile directories in it,
//! and the directories inside a profile directory that a build writes.
//! Why:
//! A pass over fifty thousand trees is longer than the bound it runs under,
//! so the order it judges them in decides when the space it frees comes out:
//! the trees whose last write is oldest are the ones that qualify,
//! and a pass that walks the file system's own order reaches young trees first and frees nothing.
//! Reading the time of a directory is one `stat` where reading the time of everything Cargo wrote in it is a walk
//! over thousands of units,
//! so the pass orders by this answer and still decides from the walk.
//! It is a hint and not a proof:
//! a write inside a unit's fingerprint directory changes none of these times,
//! so a tree may look older than it is and the walk then keeps it,
//! while a hint younger than the idle period does prove the tree is not old enough,
//! because every time read here is a time of something inside the tree.
//! A directory touched since the last write keeps a tree one more pass,
//! which is the safe direction.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function recentWriteHint(tree: string, deadline: Deadline): number | ActivityUnknown
//! ```

/// What a walk of a tree's profile directories answers.
use super::{
    ActivityUnknown,
    WalkUnknown,
    profile_dirs_of,
};
/// The run's deadline and why a tree's idleness was not read.
use crate::lean_identity::Deadline;
/// The modification time of an entry.
use std::os::unix::fs::MetadataExt;
/// The borrowed and owned path types a tree and its directories are named by.
use std::path::{
    Path,
    PathBuf,
};

/// The directory names inside a profile directory whose own time a build changes:
/// artifacts are relinked in `deps`,
/// units and their fingerprints are added in `.fingerprint`,
/// and incremental state is written under `incremental`.
/// Why it is not `INSIDE_PROFILE`:
/// that list also holds `build` and `examples`,
/// whose own times say nothing about the newest write of the units inside them,
/// and every path read here costs one `stat` of every tree of the base.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORKING_DIRECTORIES: string[] = ['deps', '.fingerprint', 'incremental'];
/// ```
const WORKING_DIRECTORIES: [&str; 3] = ["deps", ".fingerprint", "incremental"];

/// What:
/// `pub fn recent_write_hint(tree: &Path, deadline: &Deadline) -> Result<i64, ActivityUnknown>` is the newest time among a tree's root,
/// its profile directories and their working directories,
/// or why the answer is not known.
/// Why:
/// It orders the pass and answers "is this tree old enough" for most trees without the walk that answers it exactly.
/// It is a lower bound of the tree's newest write,
/// so a hint younger than the idle period proves the tree is not old enough and an older hint proves nothing.
/// A tree whose folder is gone answers the epoch,
/// which is the oldest answer there is and so sends it to the walk.
/// A walk the deadline stopped answers `DeadlinePassed`,
/// which the pass reads as no hint at all:
/// the order is no proof,
/// so a tree without one is simply judged after the trees whose time is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function recentWriteHint(tree: string, deadline: Deadline): number | ActivityUnknown
/// ```
pub fn recent_write_hint(
    tree: &Path,
    deadline: &Deadline,
) -> Result<i64, ActivityUnknown> {
    let mut newest: i64 = match std::fs::symlink_metadata(tree) {
        Ok(metadata) => metadata.mtime(),
        Err(_) => 0,
    };
    // What: `profile_dirs_of(tree, deadline)` answers the two ways this walk can fail, and each keeps its own meaning.
    // Why: a folder nothing could list leaves a write nobody saw, and a deadline that passed leaves the question for the next pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const profiles = profileDirsOf(tree, deadline); if (profiles.kind === 'deadline-passed') return { kind: 'deadline-passed' }; if (profiles.kind === 'folder-not-read') return { kind: 'folder-not-read', notRead: profiles.notRead };
    // ```
    let profiles: Vec<PathBuf> = match profile_dirs_of(tree, deadline) {
        Ok(found) => found,
        Err(WalkUnknown::DeadlinePassed) => return Err(ActivityUnknown::DeadlinePassed),
        Err(WalkUnknown::FolderNotRead(not_read)) => {
            return Err(ActivityUnknown::FolderNotRead(not_read));
        }
    };
    for profile in profiles {
        for directory in [
            profile.clone(),
            profile.join(WORKING_DIRECTORIES[0]),
            profile.join(WORKING_DIRECTORIES[1]),
            profile.join(WORKING_DIRECTORIES[2]),
        ] {
            // What: `deadline.passed()` answers no hint rather than a time read from part of the tree.
            // Why: a pass that spent its bound here has read the age of some trees and not others, and the next pass reads them again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (deadline.passed()) return { kind: 'deadline-passed' };
            // ```
            if deadline.passed() {
                return Err(ActivityUnknown::DeadlinePassed);
            }
            if let Ok(metadata) = std::fs::symlink_metadata(&directory) {
                newest = newest.max(metadata.mtime());
            }
        }
    }
    return Ok(newest);
}
