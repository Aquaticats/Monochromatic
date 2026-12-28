//! What:
//!  The record a landing puts in the journal before it moves a branch:
//!  what the batch is,
//!  where its branch was and goes,
//!  the commits it holds,
//!  and the paths it changes,
//!  with the copy of the conclusion state its cleanup compares
//!  and the reflog row its branch move writes.
//! Why:
//!  A kill between the branch move and the index install leaves this record,
//!  and a restart reads it to decide the batch from the branch
//!  (`service_land_finish.rs`).
//!  The batch's own record,
//! its conclusion copy and its row are one value and one write,
//!  so they stand in a file of their own and the landing's body stays short.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const { intent, reflog } = recordTheBatch({ context, timing, seq, first, batch, commits, old, new, unborn });
//! ```

use crate::the_background_commit_helper::landing_commits::service_built_checks::commit_content;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::the_background_commit_helper::landing_commits::service_land_git_steps_and_import_stream::batch_text::ids_of;
use crate::the_background_commit_helper::landing_commits::service_land_git_steps_and_import_stream::{
    holders_of,
    transports_of,
};
use crate::the_background_commit_helper::landing_commits::service_land_reflog::{
    Committed,
    conclusion_copy,
    kind,
    message,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::storage_failure;
use crate::the_background_commit_helper::landing_commits::service_journal::write_intent;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::service_journal_intent_text_and_parse::Intent;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    CommitRequest,
    FailureCode,
    is_zero_object,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::LandTiming;
use std::path::PathBuf;
use std::time::Instant;

/// What one landing records about its batch.
pub(crate) struct TheBatch<'a> {
    /// The journal,
    /// the Git and the lock ceiling of the landing.
    pub context: &'a LandContext,
    /// The landing's clock,
    /// which states what each stretch of the work cost.
    pub timing: &'a mut LandTiming,
    /// The batch number.
    pub seq: u64,
    /// The first request of the batch,
    /// which names the worktree,
    /// the branch and the index.
    pub first: &'a CommitRequest,
    /// The requests that land,
    /// in the order their commits are made.
    pub batch: &'a [&'a CommitRequest],
    /// The commits the batch holds,
    /// in the same order.
    pub commits: &'a [String],
    /// The value the branch named when the batch was built.
    pub old: &'a str,
    /// The commit the branch is about to name.
    pub new: &'a str,
    /// Whether the branch did not exist yet,
    /// which the row and a recovery both read.
    pub unborn: bool,
}

/// What:
///  Writes the batch's record and answers it with the reflog row of its branch move.
/// Why:
///  The row is written by the branch move and the kind it names depends on what the batch concluded,
///  so both are made here,
///  and the record is on the disk before the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reflog = rowOf(theBatch); const intent = theRecord(theBatch, reflog); writeIntent(intent); return { intent, reflog };
/// ```
///
/// # Errors
///
/// The storage failure of the journal the record could not be written in.
pub(crate) fn of(the: TheBatch<'_>) -> Result<(Intent, std::ffi::OsString), FailureCode> {
    let TheBatch {
        context,
        timing,
        seq,
        first,
        batch,
        commits,
        old,
        new,
        unborn,
    } = the;
    // What the reflog row says: the kind of commit and the first line of its message, as native Git words both
    // (`builtin/commit.c`, `update_head_with_reflog` in `sequencer.c`). A landing answers a batch with one branch move, so
    // the row names the commit that landed last, which is the value the branch now holds.
    // The commit's own object carries the message a commit Git built was never told here, and its parents say whether it
    // concludes a merge: a store the reader declines is asked of Git (`service_built_checks.rs`), never taken as no parents.
    let last: &CommitRequest = batch.last().copied().unwrap_or(first);
    let content: Option<
        crate::the_background_commit_helper::landing_commits::service_built_checks::CommitContent,
    > = commit_content(
        &context.git,
        first.repository.as_path(),
        first.common_dir.as_path(),
        new,
    );
    let parents: usize = match &content {
        Some(read) => read.parents.len(),
        None => 0,
    };
    let copy: Option<PathBuf> =
        conclusion_copy(context.journal.as_path(), seq, first.cleanup.is_some());
    let initial: bool = unborn || is_zero_object(old);
    let committed: Committed = kind(last.amend, initial, parents, copy.as_deref());
    let subject: Vec<u8> = match content {
        Some(read) => read.message,
        None => last.message.clone().into_bytes(),
    };
    let reflog: std::ffi::OsString = message(committed, subject.as_slice());
    // A commit Git built carries no list of changes: its index entries are the paths that differ from the old branch.
    let derived: bool = first.commit.is_some();
    let paths: Vec<Vec<u8>> = if derived {
        Vec::new()
    } else {
        changed_paths(batch)
    };
    let intent: Intent = Intent {
        seq,
        repository: first.repository.clone(),
        common_dir: first.common_dir.clone(),
        reference: first.reference.clone(),
        old: old.to_string(),
        new: new.to_string(),
        ids: ids_of(batch),
        // The command that will run each commit's post-commit gate, recorded with the batch so a restart's hold of that
        //  commit's push names the command that will decide it (`transaction_owner.rs`).
        commits: commits.to_vec(),
        captures: {
            let mut read: Vec<u64> = Vec::new();
            for request in batch {
                read.push(request.captured);
            }
            read
        },
        holders: holders_of(batch),
        // Whether each commit's command chose the transport its push speaks through; the values themselves live only in this
        //  service's memory (`push_record_waiting_for_its_programs`).
        transports: transports_of(batch),
        paths,
        derived,
        cleanup: first.cleanup.clone(),
        index: first.index.clone(),
        git_dir: first.git_dir.clone(),
        // The index the batch's commit was staged through, which a restart finishes the same update from and a landing
        //  reads stat data from (`index_reset_worktree_stat_carried.rs`).
        staging_index: first.staging.clone(),
        corrections: {
            let mut all: Vec<crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::CorrectionDebt> = Vec::new();
            for request in batch {
                all.extend(crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::read_correction_debts(request.scratch.as_path()));
            }
            all
        },
    };
    // What the conclusion's cleanup compares is the client's to lose: a copy is kept in the journal before the branch moves,
    // so a cleanup that fails once and is finished by a restart still removes the state (`conclusion_state_copy.rs`), and the
    //  copy's own line names the worktree it was made for.
    let conclusion_began: Instant = Instant::now();
    crate::the_background_commit_helper::landing_commits::conclusion_state_copy::keep_of_intent(
        intent.cleanup.as_ref(),
        context.journal.as_path(),
        seq,
        first.repository.as_path(),
    );
    timing.reads_split.conclusion += conclusion_began.elapsed();
    let journal_began: Instant = Instant::now();
    let written = write_intent(context.journal.as_path(), &intent);
    timing.journal += journal_began.elapsed();
    if let Err(error) = written {
        return Err(storage_failure(&error));
    }
    return Ok((intent, reflog));
}

/// What:
///  The paths the batch's own commits change or were asked to record,
///  as bytes,
///  in the order they are named.
/// Why:
///  A name is bytes,
///  and this list is what a commit prepared meanwhile leaves out of itself
///  (`owed_index_repair.rs`);
///  an exact named path whose bytes equal the old branch still needs its index entry updated after a take-back lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// batch.flatMap((request) => [...request.changes.map((change) => pathBytes(change.path)), ...request.named_paths.map(pathBytes)])
/// ```
fn changed_paths(batch: &[&CommitRequest]) -> Vec<Vec<u8>> {
    let mut named: Vec<Vec<u8>> = Vec::new();
    for request in batch {
        for change in &request.changes {
            named.push(crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(change.path.as_path()).to_vec());
        }
        for path in &request.named_paths {
            named.push(crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::path_bytes_of(path.as_path()).to_vec());
        }
    }
    return named;
}
