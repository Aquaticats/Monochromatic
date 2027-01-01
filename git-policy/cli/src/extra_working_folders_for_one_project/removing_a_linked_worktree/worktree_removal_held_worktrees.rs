//! What:
//!  The one question every automatic removal asks of a worktree a holder kept,
//!  whether its recorded holders still run,
//!  and the retry a later command starts once they are gone.
//! Why:
//!  A worktree whose removal found its clone held by other mount namespaces,
//!  must not be tried again by every command:
//!  the held-worktree record names each holder by process number and birth identity,
//!  and a removal is tried again only when every recorded holder is gone.
//!  The command that finds them gone hands the removal back to the commit service
//!  and clears the record only after the hand-over wrote its record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (stillHeld(commonDir, worktree)) return 'held';
//! retryHeldWorktreesWhenHoldersGone(context, commonDir);
//! ```

use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::creation_for_removal;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake::wake_the_service;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_queue_and_wake_hand_over::hand_over_created_worktree;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::registered_worktree;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::{
    clear_held_worktree,
    held_worktrees,
    hold_of,
    holders_alive,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Whether the worktree still has a held record whose holder processes run.
/// Why:
///  A held record whose processes are all gone is cleared here,
///  so the caller proceeds with the removal at once,
///  and a record whose recorded holder still runs keeps the automatic removal away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stillHeld(commonDir, worktree) // boolean
/// ```
pub(crate) fn the_worktree_is_still_held(
    common_dir: &Path,
    worktree: &Path,
) -> bool {
    let Ok(slot) = slot_of(worktree) else {
        return false;
    };
    let Some(held) = hold_of(common_dir, slot.as_str()) else {
        return false;
    };
    if held.worktree != worktree {
        return false;
    }
    if holders_alive(&held) {
        return true;
    }
    clear_held_worktree(common_dir, slot.as_str());
    return false;
}

/// What:
///  The one line that says how many held worktrees remain and the command that lists them.
/// Why:
///  What is left over is said in one line with its count and the command that lists it,
///  and `doctor` has each holder's details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldWorktreesLine(count) // string
/// ```
pub(crate) fn held_worktrees_line(count: usize) -> String {
    return format!(
        "monochromatic-git-policy-cli: {count} held worktree(s) are left in place while the programs holding them run; list them with `git monochromatic-git-policy-cli doctor`"
    );
}

/// What:
///  How many held worktrees still have a recorded holder that runs.
/// Why:
///  The command says what is left in place in one line with its count,
///  and `doctor` lists each one and its holders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldWorktreesLeft(commonDir) // number
/// ```
pub(crate) fn held_worktrees_left(common_dir: &Path) -> usize {
    let mut left: usize = 0;
    for held in held_worktrees(common_dir) {
        if holders_alive(&held) {
            left += 1;
        }
    }
    return left;
}

/// What:
///  The reason a queued automatic removal skips while a recorded holder still runs,
///  or nothing after clearing a record whose holders are all gone.
/// Why:
///  The service reads the same record the sweep and a command read,
///  so a record queued before the holder was recorded is not tried while it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordedHolderKeepsRemoval(commonDir, worktree) // string | undefined
/// ```
pub(crate) fn a_recorded_holder_keeps_this_removal(
    common_dir: &Path,
    worktree: &Path,
) -> Option<String> {
    let Ok(slot) = slot_of(worktree) else {
        return None;
    };
    let held = hold_of(common_dir, slot.as_str())?;
    if held.worktree != worktree {
        return None;
    }
    if holders_alive(&held) {
        return Some(format!(
            "the worktree {} is still held by the programs recorded for it; list them with `git monochromatic-git-policy-cli doctor`",
            worktree.display()
        ));
    }
    clear_held_worktree(common_dir, slot.as_str());
    return None;
}

/// What:
///  How many recorded holders still run for this worktree,
///  or nothing when no live held record names it.
/// Why:
///  A removal that found the held holders again writes one line with their count
///  and the command that lists them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// liveHeldHolderCount(commonDir, worktree) // number | undefined
/// ```
pub(crate) fn live_held_holder_count(
    common_dir: &Path,
    worktree: &Path,
) -> Option<usize> {
    let slot = slot_of(worktree).ok()?;
    let held = hold_of(common_dir, slot.as_str())?;
    if held.worktree != worktree {
        return None;
    }
    if holders_alive(&held) {
        return Some(held.holders.len());
    }
    return None;
}

/// What:
///  The one line a kept worktree's notice gives when a fresh attempt met its holders again,
///  or nothing when no recorded holder still runs.
/// Why:
///  A held worktree left in place is said in one line with its holder count
///  and the command that lists the holders,
///  and `doctor` has the details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// heldAfterAnAttempt(commonDir, worktree) // string | undefined
/// ```
pub(crate) fn held_after_an_attempt(
    common_dir: &Path,
    worktree: &Path,
) -> Option<String> {
    let count: usize = live_held_holder_count(common_dir, worktree)?;
    return Some(format!(
        "{count} holder(s) still hold its clone; list them with `git monochromatic-git-policy-cli doctor`"
    ));
}

/// Remove the held record of a worktree whose path is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// forgetGoneHeldRecord(commonDir, worktree);
/// ```
pub(crate) fn forget_a_gone_worktrees_held_record(
    common_dir: &Path,
    worktree: &Path,
) {
    if let Ok(slot) = slot_of(worktree) {
        clear_held_worktree(common_dir, slot.as_str());
    }
}

/// Remove the held record of a removed worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clearTheHeldRecordOf(commonDir, worktree);
/// ```
pub(crate) fn clear_the_held_record_of(
    common_dir: &Path,
    worktree: &Path,
) {
    if let Ok(slot) = slot_of(worktree) {
        clear_held_worktree(common_dir, slot.as_str());
    }
}

/// What:
///  Hand every held worktree whose recorded holders are gone back to the commit service,
///  clear records whose worktree is gone or unproven,
///  and answer how many removals this call queued.
/// Why:
///  A worktree whose holders all ended is tried again by the next command,
///  and a held record whose worktree no longer stands is stale.
///  Nothing is queued while a recorded holder still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// retryHeldWorktreesWhenHoldersGone(context, commonDir) // number queued
/// ```
pub(crate) fn retry_held_worktrees_when_holders_gone(
    context: &GitContext,
    common_dir: &Path,
) -> usize {
    let mut queued: usize = 0;
    for held in held_worktrees(common_dir) {
        let slot: String = held.slot.clone();
        let target: PathBuf = held.worktree.clone();
        if !target.exists() {
            clear_held_worktree(common_dir, slot.as_str());
            continue;
        }
        let Ok(registration) = registered_worktree(common_dir, target.as_path()) else {
            clear_held_worktree(common_dir, slot.as_str());
            continue;
        };
        if holders_alive(&held) {
            continue;
        }
        let Some(creation) =
            creation_for_removal(common_dir, registration.admin.as_path(), target.as_path())
        else {
            clear_held_worktree(common_dir, slot.as_str());
            continue;
        };
        match hand_over_created_worktree(
            context,
            common_dir,
            target.as_path(),
            registration.admin.as_path(),
            None,
            &wake_the_service,
            &creation,
        ) {
            Ok(_) => {
                clear_held_worktree(common_dir, slot.as_str());
                queued += 1;
            }
            Err(_not_queued) => {}
        }
    }
    return queued;
}

/// Controls of the held-worktree gate stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_held_worktrees_tests.rs"]
mod tests;
