//! What:
//!  Finishes an interrupted putting back of a merge's install before any lock wait.
//! Why:
//!  The person's captured edits come back before a reference lock makes this command wait,
//!  and a kill or a held index lock during the putting back leaves the record's marker for this step.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const early = await finishThePutBack({ place, root, record, intent, changes, target, out });
//! ```

/// The paths the merge changes.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::Change;
/// The intent record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
/// The record's install marker.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::put_back_marker_exists;
/// Where recovery runs Git.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// What recovery answers when a step refuses.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    IndexHeldAt,
    MergeRecoveryAction,
    MergeRefusal,
};
/// The settle of a merge that is putting its install back.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_put_back::{
    PutBackEnding,
    put_back_saved_line,
    put_the_install_back_awaiting,
};
/// The save of the record before the putting back.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_put_back_saving::save_merge_before_put_back;
/// Reading the reference lock that can refuse the branch write.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::reference_lock_that_can_refuse_write;
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// `Path` is a borrowed filesystem path.
/// The open merge in this checkout.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::a_merge_is_open_in;
/// The notice a saved merge prints behind a branch lock.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_notice::saved_merge_waits_for_the_branch_lock;
/// An owned filesystem path.
use std::path::PathBuf;

use std::path::Path;

pub(crate) async fn finish_the_put_back_awaiting<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    root: &Path,
    record: &Path,
    intent: &MergeIntent,
    changes: &[Change],
    target: &str,
    out: &mut W,
) -> Result<Option<MergeRecoveryAction>, MergeRefusal> {
    // What: an interrupted putting back is finished as a putting back, before any lock wait.
    // Why:  the person's captured edits come back after its steps and before a reference lock makes this command wait,
    //  and a kill or a held index lock during the putting back leaves the record's marker for this step.
    if !put_back_marker_exists(record) {
        return Ok(None);
    }
    let saved_intent: MergeIntent = if intent.side_ref.is_none() {
        save_merge_before_put_back(place, root, intent)?.intent
    } else {
        intent.clone()
    };
    let ending: PutBackEnding =
        put_the_install_back_awaiting(place, root, record, &saved_intent, changes, out).await?;
    match ending {
        PutBackEnding::Done | PutBackEnding::RestoreWaits => {
            if let Some(side_ref) = saved_intent.side_ref.as_deref() {
                let lock =
                    reference_lock_that_can_refuse_write(place, target).unwrap_or_else(|| {
                        if target == "HEAD" {
                            return place.git_dir.join("HEAD.lock");
                        }
                        return place.common_dir.join(format!("{target}.lock"));
                    });
                let line: String = put_back_saved_line(target, side_ref, lock.as_path());
                let _noted = out.write_all(line.as_bytes());
            }
            return Ok(Some(MergeRecoveryAction::IndexHeld(IndexHeldAt {
                the_merges_entries_in_the_checkout: false,
                landed: false,
                branch_moved: false,
            })));
        }
        PutBackEnding::PathsWait => {
            return Err(MergeRefusal {
                error: RecoveryError(format!(
                    "the putting back of the merge for {target} waits for the index lock; the record {} was kept and the next \
                         git command in this worktree finishes the putting back.",
                    record.display()
                )),
                began: true,
            });
        }
    }
}

/// What:
///  Whether a saved merge waits before its install for an open merge or a held commit and its lock.
/// Why:
///  A branch that moves under a merge in progress makes that merge's own commit carry this one,
///  and installing now puts this merge ahead of an earlier held commit.
pub(crate) fn waiting_before_the_install<W: std::io::Write + ?Sized>(
    place: &RecoveryPlace,
    intent: &MergeIntent,
    target: &str,
    any_installed: bool,
    began: bool,
    held_waits: bool,
    out: &mut W,
) -> Option<MergeRecoveryAction> {
    // What: a saved merge is not installed while another merge is open in this checkout.
    // Why:  the install writes the merge's paths into the index and the worktree and then moves the branch, and a branch that
    //       moves under a merge in progress makes that merge's own commit silently carry this one. Nothing of this merge is in
    //       the checkout, so the record stays and the next command after that merge is concluded finishes it.
    if !any_installed && a_merge_is_open_in(&place.git_dir) {
        return Some(MergeRecoveryAction::IndexHeld(IndexHeldAt {
            the_merges_entries_in_the_checkout: false,
            landed: false,
            branch_moved: false,
        }));
    }
    // What: a record with no side ref and nothing of the merge installed has nothing to install later, so its captured work
    //  goes back into the files and the record goes before any reference lock or held commit is waited for.
    // Why:  the merge it names was killed before it installed anything, so waiting left the person's edits out of their
    //  files while a lock stood, with no saved merge to finish.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!anyInstalled && intent.sideRef === undefined) return undefined;
    // ```
    if !any_installed && intent.side_ref.is_none() {
        return None;
    }
    // What: a merge waits whole while an earlier held commit of its branch is still kept off it or a lock can refuse its branch
    //  write.
    // Why:  installing now would put the merge ahead of that commit, and a lock refused after the install stops every command.
    //  A saved merge behind a branch lock that stays says so once for this command, naming the lock and what finishes it.
    if !began {
        let refusing_lock: Option<PathBuf> = reference_lock_that_can_refuse_write(place, target);
        if held_waits || refusing_lock.is_some() {
            if let Some(side_ref) = intent.side_ref.as_deref()
                && let Some(lock) = refusing_lock.as_deref()
            {
                let line: String = saved_merge_waits_for_the_branch_lock(target, side_ref, lock);
                let _noted = out.write_all(line.as_bytes());
            }
            return Some(MergeRecoveryAction::IndexHeld(IndexHeldAt {
                the_merges_entries_in_the_checkout: false,
                landed: false,
                branch_moved: false,
            }));
        }
    }
    return None;
}
