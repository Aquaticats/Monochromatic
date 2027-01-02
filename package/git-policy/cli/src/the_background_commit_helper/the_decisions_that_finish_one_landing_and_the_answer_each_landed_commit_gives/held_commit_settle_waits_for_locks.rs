//! What:
//!  The wait for the commit service's own index hold over a held commit,
//!  and the held commit of one branch that still waits for locks.
//! Why:
//!  A command that gives up after one short look and then reads the held record again
//!  finds the service still holding the index lock,
//!  and a command that waits for an earlier held commit asks which record of the branch stands in the way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! settleAHeldedCommitWhileTheServiceHoldsTheIndex(git, gitDir);
//! const held = waitingForTarget(git, gitDir, target, clearing);
//! ```

use crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
use crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::{
    POLL_PAUSE,
    Watch,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::{
    holder_is_running,
    marker_of,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::remove_if_unowned;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence_holder_scans::the_bounded_holder_scan_where_only_a_writer_counts;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// Whether `lock` is held by this process's own commit service,
/// so the service never waits for its own hold.
fn service_holds_the_lock(lock: &Path) -> bool {
    let Some(marked) = marker_of(lock) else {
        return false;
    };
    let Some(holder) = marked.holder.as_ref() else {
        return false;
    };
    if holder.0 == i64::from(std::process::id()) {
        return false;
    }
    return holder_is_running(Some(holder));
}

/// What:
///  What the wait for the service's live hold on `index.lock` waits for.
/// Why:
///  A merge that is made again or installed waits for the service to finish any landing
///  under its marked lock,
///  held record or not,
///  while the notices before a command wait only for a held commit of this worktree
///  that waits for the service's index lock alone:
///  with no held record nothing the command prints depends on that landing,
///  and waiting would hold every `git status` and `git diff` beside somebody's commit
///  up to the merge ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WhatTheWaitIsFor = 'the-services-landing' | 'a-held-commit';
/// ```
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum WhatTheWaitIsFor {
    /// The service finishing any landing under its marked index lock,
    /// held record or not.
    TheServicesLanding,
    /// A held commit of this worktree waiting for the service's index lock alone.
    AHeldCommit,
}

/// What:
///  Wait while the commit service's own live hold on `index.lock`
///  is landing what `what` names,
///  and settle that commit once the lock goes.
/// Why:
///  The service lands the held commit as soon as its reference lock goes;
///  a command that gives up after one short look and then reads the held record again
///  finds it waiting for the service's index lock and leaves a saved merge behind,
///  although the command is the next one after the reference lock went.
///  A lock any other program holds is not waited for,
///  and the wait ends at the merge ceiling.
///  Answers the settled and damaged records of the last settlement,
///  so a command that prints their notices does not settle the same record twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [settled, damaged] = await settleWhileTheServiceHoldsTheIndex(git, gitDir, what);
/// ```
pub(crate) fn settle_a_held_commit_while_the_service_holds_the_index(
    git: &GitContext,
    git_dir: &Path,
    what: WhatTheWaitIsFor,
) -> (Vec<(Held, Settled)>, Vec<PathBuf>) {
    let began: Instant = Instant::now();
    loop {
        let (settled, damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(git, git_dir, Clearing::Never);
        let mut service_index: Option<(PathBuf, PathBuf)> = None;
        for (held, outcome) in &settled {
            let Settled::WaitsForLocks(standing) = outcome else {
                continue;
            };
            let index_lock: PathBuf = lock_path_of(held.index.as_path());
            if standing.len() == 1
                && standing[0] == index_lock
                && service_holds_the_lock(index_lock.as_path())
            {
                service_index = Some((index_lock, held.index.clone()));
            }
        }
        // A held record that is already gone still leaves the service finishing its own landing
        //  under the same marked index lock, which a merge waits for and a command's notices do not.
        let index_lock: PathBuf = if let Some((lock, _index)) = service_index.as_ref() {
            lock.clone()
        } else if what == WhatTheWaitIsFor::TheServicesLanding
            && service_holds_the_lock(git_dir.join("index.lock").as_path())
        {
            git_dir.join("index.lock")
        } else {
            return (settled, damaged);
        };
        let index: PathBuf = git_dir.join("index");
        let remaining: Duration = MERGE_LOCK_CEILING.saturating_sub(began.elapsed());
        if remaining.is_zero() {
            // A service that has ended left the marked lock behind; the same proof that
            //  clears a dead owner's index lock sets it aside so this command can go on.
            let _cleared = remove_if_unowned(
                &SYSTEM,
                index.as_path(),
                &the_bounded_holder_scan_where_only_a_writer_counts,
            );
            return (settled, damaged);
        }
        let watch: Option<Watch> = index_lock.parent().and_then(Watch::on);
        let name: &std::ffi::OsStr = index_lock.file_name().unwrap_or_default();
        match watch.as_ref() {
            Some(active) => {
                let _released: bool = active.wait(remaining, name);
            }
            None => {
                std::thread::sleep(POLL_PAUSE.min(remaining));
            }
        }
    }
}

/// What:
///  The held commit of one branch that still waits for locks,
///  when a settlement of the worktree left it waiting.
/// Why:
///  A command that waits for an earlier held commit asks which record of the branch stands in the way,
///  and gets the record with the locks it waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = waitingForTarget(git, gitDir, target, clearing);
/// ```
pub(crate) fn waiting_for_target(
    git: &GitContext,
    git_dir: &Path,
    target: &str,
    clearing: Clearing,
) -> Option<Held> {
    let (settled, _damaged) = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(git, git_dir, clearing);
    for (earlier, outcome) in settled {
        if earlier.reference.bytes() != target.as_bytes() {
            continue;
        }
        if let Settled::WaitsForLocks(locks) = outcome {
            let mut held = earlier;
            held.locks = locks;
            return Some(held);
        }
    }
    return None;
}
