//! What:
//!  The push of every merge a recovery put on its branch,
//!  handed over by whichever command ran that recovery.
//! Why:
//!  A recovery runs at a command's start and again before a merge of the command's own reads the checkout,
//!  and either one may put a saved,
//!  parked or killed merge on its branch.
//!  Nothing else would push it:
//!  the merge's own command ended with the branch where it was.
//!
//!  The hand-over comes after the merge's record is gone,
//!  so it cannot be the only thing that owes the push:
//!  every place that removes a record whose merge the branch holds writes the push record first
//!  (`owe_the_push_of_a_merge`).
//!  A command killed,
//!  or a pass that ends on another record's error,
//!  then leaves the push record,
//!  which a running service takes by itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! oweThePushOfAMerge(intent);  // before the merge record is removed
//! handOverTheFinishedMerges(context, worktreeRoot, environment, await recoverInterruptedMerges(place), stderr);
//! ```

use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    MergeRecoveryOutcome,
    MergeRefusal,
};
/// Import the questions about the branch a settle asks Git.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_reads::{
    is_ancestor_awaiting,
    resolve_commit_awaiting,
};
/// Import the judgement of the push trigger,
/// the watch it judges and the record it leaves.
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_trigger_ahead_of_upstream::the_moved_tip_or_why;
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_trigger_watched_branch::watch_of_a_branch;
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_record_of_a_moved_branch::write_push_record_or_why;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
#[cfg(unix)]
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::{
    Phase,
    reach_transaction_phase,
};
#[cfg(unix)]
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    IndexHeldAt,
    MergeRecoveryAction,
};
/// Import the hand-over a merge of this command's own would make,
/// and the watch a finished merge's record stands in for.
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_trigger_watched_branch::watch_of_a_finished_merge;
#[cfg(unix)]
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::handing_a_push_to_the_commit_service::hand_over_if_ahead;
#[cfg(unix)]
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;

/// What:
///  Write the push record a merge's branch owes,
///  before the merge's record is removed.
///  `tip` is the commit the branch names,
///  which holds the merge.
/// Why:
///   Between the branch's move and the push record,
///  the merge record is what a later command settles again;
///  after the push record,
///  the service pushes it whatever becomes of this command.
///   The judgement is the trigger's own,
///  without its question about `HEAD`:
///  a branch already on its upstream or diverged from it owes nothing.
///  Settings or a repository that cannot be read say nothing either way,
///  so the record is written and the service decides.
///
/// # Errors
///
/// The record could not be written,
/// so the merge record must stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (theTriggerWouldPush(watch, tip) || unreadable) writePushRecord(root, gitDir, branch, tip, oldOid);
/// ```
#[cfg(unix)]
pub(crate) fn owe_the_push_of_a_merge(
    git: &GitContext,
    git_dir: &Path,
    intent: &MergeIntent,
    tip: &str,
) -> Result<(), RecoveryError> {
    let Some(branch) = intent.target_ref.as_deref() else {
        return Ok(());
    };
    let root: &Path = intent.repository_root.as_path();
    let environment: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let watched = watch_of_a_branch(
        root,
        git.real_git.as_path(),
        git.overlay.as_slice(),
        environment.as_slice(),
        branch,
        intent.old_oid.as_str(),
    );
    let owed: bool = match watched {
        None => true,
        Some(watch) => match the_moved_tip_or_why(&watch, tip.to_owned()) {
            Ok(_judged) => true,
            Err(why) => {
                debug(
                    "oweThePush",
                    format!(
                        "the merge on {branch} at {tip} owes no push: {} ({})",
                        why.reason, why.detail
                    )
                    .as_str(),
                );
                matches!(
                    why.reason,
                    "upstream-config-unreadable" | "object-database-unopened"
                )
            }
        },
    };
    if !owed {
        return Ok(());
    }
    if let Err(why) = write_push_record_or_why(root, git_dir, branch, tip, intent.old_oid.as_str())
    {
        return Err(RecoveryError(format!(
            "the push of the merge on {branch} could not be queued, so the merge record was kept: {why}"
        )));
    }
    if let Err(error) = reach_transaction_phase(Phase::MergePushOwed, None) {
        return Err(RecoveryError(format!("{error}")));
    }
    return Ok(());
}

/// Without file system readers for this platform,
/// nothing is queued.
#[cfg(not(unix))]
pub(crate) fn owe_the_push_of_a_merge(
    _git: &GitContext,
    _git_dir: &Path,
    _intent: &MergeIntent,
    _tip: &str,
) -> Result<(), RecoveryError> {
    return Ok(());
}

/// What:
///  `owe_the_push_of_a_merge` for a settle,
///  which first asks Git whether the branch holds the merge:
///  the merge commit itself,
///  or the commit the merge brought in,
///  which a merge made again on a newer head holds under another commit.
/// Why:
///   A record is removed for merges that never reached their branch too,
///  and nothing that did not happen is to be pushed.
///
/// # Errors
///
/// Git could not be asked,
/// or the record could not be written;
/// the merge record must stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (await holds(branch, intent.newOid) || await holds(branch, `${intent.newOid}^2`)) oweThePushOfAMerge(intent, tip);
/// ```
pub(crate) async fn owe_the_push_if_the_branch_holds_the_merge_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
) -> Result<(), RecoveryError> {
    let Some(branch) = intent.target_ref.as_deref() else {
        return Ok(());
    };
    let Some(tip) = resolve_commit_awaiting(place, root, branch).await? else {
        return Ok(());
    };
    let brought_in: Option<String> =
        resolve_commit_awaiting(place, root, format!("{}^2", intent.new_oid).as_str()).await?;
    for merged in std::iter::once(intent.new_oid.as_str()).chain(brought_in.as_deref()) {
        let holds: bool = match is_ancestor_awaiting(place, root, merged, tip.as_str()).await {
            Ok(found) => found,
            Err(refusal) => return Err(refusal.error),
        };
        if holds {
            return owe_the_push_of_a_merge(
                &place.git,
                place.git_dir.as_path(),
                intent,
                tip.as_str(),
            );
        }
    }
    return Ok(());
}

/// What:
///  `owe_the_push_if_the_branch_holds_the_merge_awaiting` for the settle of a merge whose branch moved on,
///  which removes the record only where `keep_record` is false,
///  and refuses in that settle's own terms.
/// Why:
///   A branch that moved past the merge commit still holds it,
///  and that settle drops the record by itself.
///
/// # Errors
///
/// The push could not be queued or Git could not be asked;
/// the record stays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (!keepRecord) await oweThePushIfTheBranchHoldsTheMerge(place, root, intent); // throws MergeRefusal
/// ```
pub(crate) async fn owe_before_a_moved_branch_drops_the_record_awaiting(
    place: &RecoveryPlace,
    root: &Path,
    intent: &MergeIntent,
    keep_record: bool,
    began: bool,
) -> Result<(), MergeRefusal> {
    if keep_record {
        return Ok(());
    }
    return match owe_the_push_if_the_branch_holds_the_merge_awaiting(place, root, intent).await {
        Ok(()) => Ok(()),
        Err(error) => Err(MergeRefusal {
            error,
            began,
        }),
    };
}

/// What:
///  Hand the push over for every settled merge that is on its branch now.
/// Why:
///   A merge saved or parked for a later command leaves its own command with a branch that did not move,
///  and a killed one leaves it with nobody to hand anything over,
///  so the command that finishes it is the one that can.
///   The trigger judges the branch as after a merge of this command:
///  grown from the commit the record names,
///  and ahead of its upstream or without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const done of outcomes.filter(isOnItsBranch)) await watchOfAFinishedMerge(done).handOverIfAhead('merge', stderr);
/// ```
#[cfg(unix)]
pub(crate) fn hand_over_the_finished_merges(
    context: &GitContext,
    worktree_root: &Path,
    environment: &[(OsString, OsString)],
    outcomes: &[MergeRecoveryOutcome],
    out: &mut dyn Write,
) {
    for outcome in outcomes {
        let on_its_branch: bool = matches!(
            outcome.action,
            MergeRecoveryAction::Completed
                | MergeRecoveryAction::AlreadyLanded
                | MergeRecoveryAction::MergedAgain
                // An index lock can stop what follows the branch's move; `landed` is what says the branch names the merge.
                // `branch_moved` says it names some other commit, which no command that adds commits asked to push.
                | MergeRecoveryAction::IndexHeld(IndexHeldAt { landed: true, .. })
        );
        if !on_its_branch {
            continue;
        }
        let Some(branch) = outcome.target_ref.as_deref() else {
            continue;
        };
        match watch_of_a_finished_merge(
            worktree_root,
            context.real_git.as_path(),
            context.overlay.as_slice(),
            environment,
            branch,
            outcome.old_oid.as_str(),
        ) {
            Ok(watch) => hand_over_if_ahead(&watch, "merge", out),
            Err(refusal) => debug(
                "handOverTheFinishedMerges",
                format!(
                    "the finished merge of {branch} hands nothing over: {}",
                    refusal.detail
                )
                .as_str(),
            ),
        }
    }
}

/// Without file system readers for this platform,
/// nothing is handed over.
#[cfg(not(unix))]
pub(crate) fn hand_over_the_finished_merges(
    _context: &GitContext,
    _worktree_root: &Path,
    _environment: &[(OsString, OsString)],
    _outcomes: &[MergeRecoveryOutcome],
    _out: &mut dyn Write,
) {
}
