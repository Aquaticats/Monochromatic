//! What:
//!  What a round reads about the branch before it decides the merge:
//!  the owed index update a landed commit left,
//!  the merge shape the command asks for or the reason to forward it,
//!  the merge another command left open in this checkout,
//!  and an earlier held commit of this branch that still waits for a lock.
//! Why:
//!  Each of the four runs before the round reads the branch's settings or paths,
//!  and each touches real Git or the checkout,
//!  so they stand together beside the round and keep it inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const shape = mergeShapeOrForward(input, session, gitDir);
//! const openMerge = openMergeAndMarkersOrForward(reference, session, gitDir);
//! const heldAhead = heldCommitWaitingForThisBranch(session, gitDir);
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The merge that is open in this checkout.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_a_merge_that_is_open::AnOpenMerge;
/// The bounded wait for the merge another command left open.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_open_merge::the_merge_that_outlasted_its_wait;
/// The wait for an open merge before a command this wrapper forwards to native Git.
use crate::merging_without_touching_your_files::making_the_merge_and_putting_it_in_the_checkout::merge_isolation_round_waiting_for_a_forwarded_command::wait_before_a_forwarded_command;
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The values an isolated merge passes between its steps,
/// the command's own ending,
/// and the markers of other operations in progress.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IN_PROGRESS_MARKERS,
    IsolatedMergeInput,
    TAG,
};
/// The command-line reading.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_options::{
    MergeShape,
    ParsedMerge,
    parse_merge_shape,
};
/// The settled outcome a held commit gives when its locks still stand.
use crate::the_background_commit_helper::landing_commits::held_commit_settle_outcomes::Settled;
/// The settlement of the worktree's held commits,
/// and whether it may remove a lock.
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle;
use crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle_what_stands_in_the_way::Clearing;
/// The record of a commit held off its branch by a lock.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::Held;
/// The landed commit's owed index update.
use crate::what_a_landed_commit_owes_the_index::owed_index_settle_before_a_command::settle_owed_index_updates;
/// Real Git.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitContext,
    GitOutput,
};
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Settle the index update a landed commit of this worktree still owes,
///  before the round reads the branch.
/// Why:
///  The round reads the index and the worktree,
///  and a failure to settle is logged while the merge goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleOwedUpdateBeforeTheRound(atTheTop, root, gitDir): void; // logs a failure
/// ```
pub(super) fn settle_owed_update_before_the_round(
    at_the_top: &GitContext,
    root: &Path,
    git_dir: &Path,
) {
    if let Err(reason) =
        settle_owed_index_updates(at_the_top, root, git_dir, git_dir.join("index").as_path())
    {
        debug(
            TAG,
            format!("the landed commit's owed update was not settled first: {reason}").as_str(),
        );
    }
}

/// What:
///  The merge shape the command asks for and the reference spelling its target,
///  or the ending that forwards a merge native Git runs.
/// Why:
///  A merge the parser does not support,
///  and one whose commit word is not UTF-8 text,
///  waits for an open merge first and then goes to native Git.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function mergeShapeOrForward(input, session, gitDir): { shape, reference };
/// ```
pub(super) fn merge_shape_or_forward(
    input: &IsolatedMergeInput<'_>,
    session: &Session,
    git_dir: &Path,
) -> Result<(MergeShape, String), Bail> {
    let shape: MergeShape = match parse_merge_shape(input.command.region()) {
        ParsedMerge::Supported(found) => found,
        ParsedMerge::Unsupported(reason) => {
            debug(
                TAG,
                format!("native Git runs this merge: {reason}").as_str(),
            );
            wait_before_a_forwarded_command(input.command.region(), session, git_dir);
            return Err(Bail::Forward(None));
        }
    };
    let Some(reference) = shape.reference.to_str().map(String::from) else {
        // What: a merge whose one commit word is not UTF-8 text is handed to native Git, and it waits first like every
        //       other command this wrapper cannot complete.
        // Why:  this reader reads such a word as the merge's commit, and turning it into a text reference is the one
        //       step it cannot take; beside an open merge native Git refused it at once with status 128, which is the
        //       state the owner's answer of 2026-12-04 removes for every form a merge can be typed in.
        wait_before_a_forwarded_command(input.command.region(), session, git_dir);
        return Err(Bail::Forward(None));
    };
    return Ok((shape, reference));
}

/// What:
///  The merge another command left open in this checkout,
///  after the wait for it,
///  or the ending that forwards a merge while another operation is in progress.
/// Why:
///  Native Git refuses every merge of a checkout that holds unmerged files,
///  and the open merge's commit moves the branch this one would be computed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openMergeAndMarkersOrForward(reference, session, gitDir): AnOpenMerge | undefined;
/// ```
pub(super) fn open_merge_and_markers_or_forward(
    reference: &str,
    session: &Session,
    git_dir: &Path,
) -> Result<Option<AnOpenMerge>, Bail> {
    let open_merge: Option<AnOpenMerge> =
        the_merge_that_outlasted_its_wait(reference, session, git_dir);
    for name in IN_PROGRESS_MARKERS {
        if git_dir.join(name).exists() {
            // The merge that is open is this command's to save, and it was waited for above; every other operation in
            //  progress is native Git's to report.
            if open_merge.is_some() && *name == "MERGE_HEAD" {
                continue;
            }
            return Err(Bail::Forward(None));
        }
    }
    return Ok(open_merge);
}

/// What:
///  The earlier held commit of the branch this merge is made on that still waits for a lock,
///  after settling every held commit of the worktree in batch order.
/// Why:
///  A merge must never read the branch and land before a held commit of that branch,
///  and settling first lets a held commit whose lock is gone land on the branch the merge then reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function heldCommitWaitingForThisBranch(session, gitDir): Held | undefined {
///   const branch = symbolicRefHead(session); if (!branch) return undefined;
///   for (const [earlier, outcome] of all(session.context, gitDir, Clearing.Proved)) {
///     if (earlier.reference !== branch) continue;
///     if (outcome.kind === 'waitsForLocks') return { ...earlier, locks: outcome.locks };
///   }
///   return undefined;
/// }
/// ```
pub(super) fn held_commit_waiting_for_this_branch(
    session: &Session,
    git_dir: &Path,
) -> Option<Held> {
    let named: GitOutput = session.run(&["symbolic-ref", "--quiet", "HEAD"]).ok()?;
    if !named.succeeded() {
        return None;
    }
    let branch: String = String::from_utf8_lossy(named.stdout.as_slice())
        .trim()
        .to_owned();
    let (settled, _damaged) = held_commit_settle::all(&session.context, git_dir, Clearing::Proved);
    for (earlier, outcome) in settled {
        if earlier.reference.bytes() != branch.as_bytes() {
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
