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
//! In TS you'd write (pseudocode):
//! ```ts
//! handOverTheFinishedMerges(context, worktreeRoot, environment, await recoverInterruptedMerges(place), stderr);
//! ```

use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryOutcome;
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
                format!("the finished merge of {branch} hands nothing over: {}", refusal.detail)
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
