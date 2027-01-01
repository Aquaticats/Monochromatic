//! What:
//!  Takes the index lock for a batch that is ready to land,
//! notes the wait in the timing and the log,
//! starts making the markers of the two batches after it,
//! and cleans up when the lock is refused.
//! Why:
//!  It is a self-contained step of a landing,
//! and a file of its own keeps `land_batch_body` short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const held = await takeIndexLock(...)
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::what_a_wait_for_the_index_lock_found_and_where_its_time_went::service_index_found::WaitNotes;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::holding_the_lock_after_it_is_placed::IndexLock;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_hold_on_the_index_lock::acquire_noting_wait_within;
use crate::the_background_commit_helper::landing_commits::the_commit_a_side_reference_did_not_keep::keep_an_unlanded_commit;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::Announcer;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    CommitRequest,
    FailureCode,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::LandTiming;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_wait_line::wait_line;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::path::Path;
use std::time::Duration;
use std::time::Instant;

/// What:
///  Takes the index lock for a batch,
/// noting how long it waited and who held it;
/// when the lock is refused the intent is forgotten,
///  the built commit is kept on a side ref and the reference the batch held it on is let go of.
/// Why:
///  The lock is asked for after the objects and the intent are made,
/// so it is held for the branch move and the index build only;
///  a refusal leaves nothing that a restart of the service could land.
///  The refusal is not always another program's lock:
///  a repository that turned read-only,
///  a permission the process does not have,
///  a full disk or a stale lock that cannot be removed all refuse it too,
///  and each of them answers a batch whose commit Git built and no branch names.
///  So every refusal keeps the commit and tells the person where it is
///  (`keep_an_unlanded_commit`):
///  the scratch reference goes only once another reference names the commit,
///  and it stays when the keep cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = await takeIndexLock(git, journal, lockCeiling, first, seq, announce, timing, newTip, scratch) // throws a failure code
/// ```
pub(crate) fn take_index_lock(
    git: &GitContext,
    journal: &Path,
    lock_ceiling: Duration,
    first: &CommitRequest,
    seq: u64,
    announce: &dyn Announcer,
    timing: &mut LandTiming,
    new: &str,
    scratch: &str,
) -> Result<IndexLock, FailureCode> {
    let repository: &Path = first.repository.as_path();
    // What: The locks a killed command left in this repository are met before this landing waits for the index.
    // Why:  A restarted service meets the lock of the service that was killed holding it. The service's own reclaimer removes a
    //       marked lock whose holder is gone, and the wrapper's record proves a Git the wrapper started is gone, so the commit
    //       lands at once instead of the wait reaching its ceiling and withdrawing the change.
    let mut notices = crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::push_deadline_advice::notices_writer();
    let _cleared: usize = crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::abandoned_locks::clear_abandoned_locks_telling(
        crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::abandoned_locks::roots_of_git_directory(
            first.index.parent().unwrap_or(repository),
        )
        .as_slice(),
        notices.as_mut(),
    );
    let waiting_since: Instant = Instant::now();
    let mut notes: WaitNotes = WaitNotes::default();
    let taken = acquire_noting_wait_within(
        first.index.as_path(),
        seq,
        lock_ceiling,
        announce,
        &mut notes,
    );
    let waited: std::time::Duration = waiting_since.elapsed();
    timing.lock_wait += waited;
    // A pass over the batch that found the lock free has nothing to add to what an earlier pass found held.
    if notes.looks > 0 || timing.attempts == 1 {
        timing.lock_holder.clone_from(&notes.holder);
        timing.lock_notes = notes.clone();
    }
    // The wait is written down when it ends, not with the answer, so a landing that fails later still leaves it.
    if let Some(line) = wait_line(seq, repository, waited, &notes, taken.is_ok()) {
        // A lock that was refused fails the commit, so the line stands out from a wait that ended in the lock.
        let priority: Priority = if taken.is_ok() {
            Priority::Info
        } else {
            Priority::Error
        };
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log_entry(
            priority,
            line.as_str(),
            &[("CLI_GIT_BATCH", seq.to_string())],
        );
    }
    match taken {
        Ok(lock) => {
            // What:
            //  The markers of the two batches after this one are started now,
            // while this landing holds the lock and moves the branch.
            // Why:
            //  The making is seconds long on a loaded disk when its flush is the caller's,
            // and it used to start after the landing's answer,
            // so the next commit
            //  met it still running (`lock_stage_kind=pre`,
            // 9 to 13 s measured 2026-11-10).
            //  Starting them here spends the landing's own seconds on them and leaves the next commit a finished marker usually,
            //  and the one after it the spare.
            //  The batches after this one land on this index and are numbered one and two more, which is known now.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const held = await takeIndexLock(...); prestage.start(first.index, seq + 1); prestage.start(first.index, seq + 2);
            // ```
            crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::marker_of_the_next_batch::start(
                first.index.as_path(),
                seq.saturating_add(1),
            );
            crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::marker_of_the_next_batch::start(
                first.index.as_path(),
                seq.saturating_add(2),
            );
            return Ok(lock);
        }
        Err(failure) => {
            // An index lock whose owner nothing proves gone is held, not lost: the intent and the side reference stay for the
            //  held-commit record the caller publishes, and the commit lands by itself once the lock is gone.
            if failure.code == FailureCode::IndexInUse {
                return Err(failure.code);
            }
            // Nothing moved: forget the intent, so a restart of the service cannot land the batch later (owner, 2026-11-03: "No,
            //  keep it for a retry"), keep the built commit on a side ref the message names, and let go of the reference the batch
            //  held it on. The commit is on no branch whatever refused the lock, so the lock's own code decides nothing about it:
            //  a refusal that is not another program's lock (a read-only Git directory, a permission, a full disk, a stale lock
            //  nothing can remove) loses the commit exactly as one that is.
            let _intent_removed =
                std::fs::remove_file(crate::the_background_commit_helper::landing_commits::service_journal_file_names::batch_path(
                    journal,
                    seq,
                    OPEN_EXTENSION,
                ));
            let _kept = keep_an_unlanded_commit(git, repository, seq, scratch, new, announce);
            return Err(failure.code);
        }
    }
}

/// Controls for taking the index lock stay out of the release executable.
#[cfg(test)]
#[path = "service_land_take_index_lock_tests.rs"]
mod tests;
