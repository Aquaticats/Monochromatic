//! What:
//!  The subvolumes this program left inside a worktree for its commit service to delete,
//!  moved out of that worktree before its removal hands anything to the kernel or to Git,
//!  and the volume that is nobody's but the person's,
//! which the removal refuses.
//! Why:
//!  A removal of a subvolume worktree hands the worktree's own subvolume to the commit service by renaming it
//!  inside the directory it holds (`worktree_remove_hand_over.rs`),
//!  and when that worktree stood inside another one,
//!  the renamed subvolume stands inside the outer worktree.
//! That is the state on 2026-11-11T22:30:57-05:00,
//!  when a nested worktree was removed and the removal of the outer one,
//!  minutes later,
//!  found `cli-git-deleting-000000000001f5f7` below its own root.
//! The destroy of the outer subvolume cannot go through a tree that holds another subvolume (`ENOTEMPTY`),
//! so the outer removal refused,
//!  and the person was told to delete this program's own leftover with the btrfs tool.
//!  What stands at such a name is not the person's:
//! the removal that renamed it proved the worktree clean and unlocked,
//!  and the record of the delete outlives the command,
//!  so the outer removal moves it out of the tree as well,
//!  with a record of its own,
//!  and goes on.
//! Nothing here deletes a subvolume:
//! a rename is bounded,
//!  and the destroy is the service's work
//! (`doc/planning/git-policy-cli-btrfs-transaction-waits.md`).
//!  A name is no proof of what stands at it,
//! so an entry that has the shape of this program's name and is no subvolume
//!  is somebody else's and is refused with every other volume below the root.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const below = await takeThePendingDeletionsBelow({ commonDir, held, target }); // clear | foreign | unreadable
//! ```

use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_id;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::is_subvolume_root;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_around_look::{
    BoundaryLook,
    look_for_boundaries,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::subvolume_remove_walk_boundary_and_refusal::Boundary;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_holds_the_worktree::Held;
// What:     `use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::{DELETING_PREFIX, leave_a_subvolume_for_the_service};`
//           imports the prefix of a leaving name and the step that moves one out of a tree.
// Why:      Both are written by the hand-over's own subject file, and naming that
//           file rather than the hand-over keeps this file off the hand-over, whose
//           record is not what it reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DELETING_PREFIX, leaveASubvolumeForTheService } from './worktree_removal_leaves_a_subvolume_for_the_service';
// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::{
    DELETING_PREFIX,
    leave_a_subvolume_for_the_service,
};
use std::fs::File;
use std::path::Path;

/// The number of hexadecimal digits the subvolume id in a leaving name takes.
/// Why:
///   The name is `cli-git-deleting-` and the id in sixteen hexadecimal digits
/// (`deleting_name`),
/// so a name of that shape is one this program made and no other directory is.
const IDENTIFIER_DIGITS: usize = 16;

/// What:
///  What one walk below a worktree's root found once every subvolume this program left for the service is out of
///  the way.
/// Why:
///   Three answers need three next steps:
/// the removal goes on,
/// it refuses while nothing has happened,
/// or the tree proves nothing and the removal is Git's,
/// which is what it was before the proof existed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VolumesBelow = { kind: 'clear' } | { kind: 'foreign'; found: Boundary } | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum VolumesBelow {
    /// Nothing below the root but what this program left there,
    /// which is now out of the tree.
    Clear,
    /// A subvolume or a mount point this program did not leave.
    Foreign(Boundary),
    /// A tree that cannot be read for what stands below it.
    Unreadable(String),
}

/// What:
///  Whether this program wrote the name `path` has while it left a subvolume for the service to delete.
/// Why:
///   The name is the only thing a walk reads before it decides whether to open an entry,
/// and a name of the
///  shape `cli-git-deleting-<16 lowercase hexadecimal digits>` is one nothing but `deleting_name` makes
///  (`{id:016x}`).
/// An upper-case digit is no part of that shape,
/// and a directory somebody named with one is theirs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mine = /^cli-git-deleting-[0-9a-f]{16}$/.test(name);
/// ```
pub(crate) fn is_a_leaving_name(path: &Path) -> bool {
    let Some(found) = path.file_name() else {
        return false;
    };
    let Some(name) = found.to_str() else {
        return false;
    };
    let Some(identifier) = name.strip_prefix(DELETING_PREFIX) else {
        return false;
    };
    if identifier.len() != IDENTIFIER_DIGITS {
        return false;
    }
    for byte in identifier.bytes() {
        if !(byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) {
            return false;
        }
    }
    return true;
}

/// What:
///  Whether the subvolume standing at `path` is the one its own name spells.
/// Why:
///   The name a hand-over gives a leftover is the subvolume's id in sixteen hexadecimal digits,
///  and the id names one subvolume for good,
///  so the two agreeing is what makes a directory at that name this program's own.
///  A person can read a subvolume's id and name a directory after it,
///  which is why the name alone proves nothing:
///  a walk that took it for proof renamed their subvolume into the registration's own folder,
///  where the commit service destroys it,
///  and a destroy cannot be undone (issue 6428's finding 10).
///  A name whose digits are not a number,
///  or a directory whose id cannot be read,
///  proves nothing either,
///  and the directory is then somebody's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theirs = theIdTheNameSpells(path) !== subvolumeIdOf(path);
/// ```
fn the_subvolume_is_the_one_its_name_spells(path: &Path) -> bool {
    let Some(file_name) = path.file_name() else {
        return false;
    };
    let Some(name) = file_name.to_str() else {
        return false;
    };
    let Some(digits) = name.strip_prefix(DELETING_PREFIX) else {
        return false;
    };
    let Some(spelled) = u64::from_str_radix(digits, 16).ok() else {
        return false;
    };
    let Ok(held): Result<File, std::io::Error> = File::open(path) else {
        return false;
    };
    return matches!(subvolume_id(&held, path), Ok(found) if found == spelled);
}

/// What:
///  Move every subvolume this program left below `target` out of that tree,
///  and answer what else stands below it,
///  or the reason a leftover could not be moved.
/// Why:
///   A nested worktree's removal leaves its subvolume inside the outer worktree,
/// and the outer removal cannot destroy a tree that holds it;
/// the leftover is this program's own,
/// so it goes to the service like the worktree's own subvolume does,
/// and the person is never told to delete it by hand
/// (a reported case,
///  2026-11-11T22:31:17-05:00).
///  The look that answers the second question widens nothing,
/// because a volume another process put there stays where it stands and keeps the mode it had:
/// a look that chmod'd the directories on the way to it would change state the removal must not touch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const below = await takeThePendingDeletionsBelow({ commonDir, held, target });
/// ```
///
/// # Errors
///
/// The words for a leftover that cannot be recorded or moved,
/// which is the reason the removal refuses while nothing of the worktree has changed.
pub(crate) fn take_the_pending_deletions_below(
    common_dir: &Path,
    held: &Held,
    target: &Path,
) -> Result<VolumesBelow, String> {
    loop {
        let look: BoundaryLook = look_for_boundaries(&held.target, target);
        let mut foreign: Vec<Boundary> = Vec::new();
        let mut moved: bool = false;
        for found in look.found {
            // What stands at the name is asked of the entry itself: a directory this program renamed is a subvolume,
            // and anything else at that name is somebody else's.
            // A name is no proof of what stands at it: the leftover this program made is the subvolume its own name
            // spells, and a directory at that name holding another subvolume's bytes is somebody else's, refused with every
            // other volume below the root.
            if is_a_leaving_name(found.path.as_path())
                && is_subvolume_root(found.path.as_path()).unwrap_or(false)
                && the_subvolume_is_the_one_its_name_spells(found.path.as_path())
            {
                leave_a_subvolume_for_the_service(
                    common_dir,
                    found.path.as_path(),
                    held.parent_path.as_path(),
                )?;
                moved = true;
                continue;
            }
            foreign.push(found);
        }
        // The rename changed the tree, so what stands below it is looked at again; a leftover that cannot be moved stops the
        // loop with the reason instead.
        if moved {
            continue;
        }
        if let Some(found) = foreign.into_iter().next() {
            return Ok(VolumesBelow::Foreign(found));
        }
        return match look.unreadable {
            Some(reason) => Ok(VolumesBelow::Unreadable(format!(
                "the tree of {} cannot be walked for a subvolume of its own ({reason})",
                target.display()
            ))),
            None => Ok(VolumesBelow::Clear),
        };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_takes_its_pending_deletions_tests.rs"]
mod tests;
