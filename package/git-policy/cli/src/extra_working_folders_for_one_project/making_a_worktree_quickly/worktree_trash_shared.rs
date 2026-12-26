//! What:
//!  The leave-out's counts,
//!  its snapshot note,
//!  and the path checks its walk and leave-out share.
//! Why:
//!  The counts cross the leave-out's boundary to the add,
//!  and the walk and the leave-out ask the same path questions,
//!  so these stand in one file both use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pruned: Pruned = { count, trash, takenOver, walked };
//! ```

use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_leave_out_counts::WalkWork;
use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::worktree_trash_manifest::TrashManifest;
use std::path::Path;

/// The line a snapshot of the main checkout adds to what Git prints,
/// unless `--quiet` was given.
/// Why:
/// a snapshot carries the whole ignored state itself,
/// so no copy summary appears;
/// this says what happened instead.
pub const MAIN_SNAPSHOT_NOTE: &str = "monochromatic-git-policy-cli: made the worktree as a snapshot of the main checkout; nested worktrees, caches, run records and the stage containers of other commands were left out.\n";

/// What the leave-out made and moved,
/// how many directories it set aside,
/// and how many of them an earlier add had left in the trash parent.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pruned {
    /// How many directories were set aside,
    /// moved into the trash or removed in place.
    pub count: usize,
    /// The trash directory with the identity of every directory moved into it;
    /// absent when nothing was moved into a trash.
    pub trash: Option<TrashManifest>,
    /// How many of the directories moved into the trash came from an earlier add's trash,
    /// which no other command of this add would ever empty.
    ///  A routine add takes over none:
    /// the stand-ins and the `.git` copy it hands over are its own.
    pub taken_over: usize,
    /// What the walk that found them listed and asked for.
    pub walked: WalkWork,
}
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::Trash;
use crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_set_aside::make_trash;

/// Whether `path` is `ancestor` or lies below it.
pub(crate) fn path_is_at_or_below(
    path: &[u8],
    ancestor: &[u8],
) -> bool {
    if path == ancestor {
        return true;
    }
    return path.len() > ancestor.len()
        && path.starts_with(ancestor)
        && path.get(ancestor.len()) == Some(&b'/');
}

/// Whether the path is a directory itself,
/// not a link to one;
/// a path that cannot be examined is not.
pub(crate) fn is_directory_itself(path: &Path) -> bool {
    return match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata.is_dir(),
        Err(_unreadable) => false,
    };
}
