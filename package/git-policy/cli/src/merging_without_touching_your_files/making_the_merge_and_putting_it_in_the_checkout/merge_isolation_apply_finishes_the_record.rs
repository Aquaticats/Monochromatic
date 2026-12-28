//! What:
//!  What an isolated merge that landed writes down and drops once its carried work has ended:
//!  the finished marker of the carry,
//!  the capture ref,
//!  the push the branch owes,
//!  and the merge's record.
//! Why:
//!  A kill between these steps leaves the record behind for the next command to settle,
//!  so each step is ordered against the record it outlives.
//!  It stands beside the writing half of the merge so that file stays inside the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! finishTheRecord({ session, plan, intent, record, reportStderr }); // throws Bail
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The words a merge that could not be finished now prints.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_apply_findings::a_refused_cleanup;
/// The hand-over of the push this merge's branch owes.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_handing_over_finished_merges::owe_the_push_of_a_merge;
/// The marker phase a control arms before the record goes.
use crate::merging_without_touching_your_files::reading_the_checkout_where_a_merge_or_pull_would_write::merge_isolation_apply_record::reach_phase;
/// The marker phases a crash control arms.
use crate::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::Phase;
/// The ref that keeps the person's bytes while the record names them.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_carry_ref::drop_capture_ref;
/// The questions an isolated merge asks Git.
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_git_reads::Session;
/// The intent record,
/// and its removing once the merge has ended.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    remove_merge_intent,
};
/// The values an isolated merge passes between its steps.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    Plan,
    TAG,
};
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Finish the record of a merge whose carried work has ended.
/// Why:
///  The record names the capture the worktree now holds,
///  and the push is queued before the record goes so a kill leaves one of the two for the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishTheRecord({ session, plan, intent, record, reportStderr }): void;
/// ```
pub(super) fn finish_the_record(
    session: &Session,
    plan: &Plan<'_>,
    intent: &MergeIntent,
    record: &Path,
    report_stderr: &mut String,
) -> Result<(), Bail> {
    let git_dir: &Path = plan.git_dir;
    let root: &Path = plan.root;
    // The record's carry has ended, and that is written beside the record before the capture's ref is decided: a kill
    //  between the two steps then leaves a record whose next settle needs nothing from the objects and drops a ref that is
    //  dropped already or still there (`merge_isolation_journal.rs`, `mark_carry_finished`).
    let finish_recorded: bool = match plan.carried {
        Some(_) => {
            match crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::mark_carry_finished(record) {
                Ok(()) => true,
                Err(error) => {
                    debug(TAG, format!("the finish of the merge's carried work could not be recorded: {error}").as_str());
                    false
                }
            }
        }
        None => true,
    };
    // The record was the last thing that named the capture, so its bytes are in the checkout and the ref goes first: a
    //  deletion another command's lock blocked keeps the record, and the next command's recovery retries it instead of the
    //  name being left for a person to clean up (a cross-vendor audit of alpha.12). A finish that could not be recorded
    //  keeps both, so the next command does both again rather than dropping the name this one could not vouch for.
    let gone: bool = match plan.carried {
        Some(capture) if finish_recorded => {
            drop_capture_ref(&session.context, git_dir, root, capture, Some(record))
        }
        Some(_) => false,
        None => true,
    };
    if gone {
        // What: The push this merge's branch owes is written before the merge's record goes,
        //       and a record whose push could not be queued stays for the next command.
        // Why:  The hand-over runs after this command's answer, and a command killed before it would leave nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { oweThePushOfAMerge(intent, newOid); removeMergeIntent(record); } catch (error) { log(error); }
        // ```
        match owe_the_push_of_a_merge(&session.context, git_dir, intent, plan.new_oid) {
            Ok(()) => {
                if let Err(error) = remove_merge_intent(record) {
                    debug(
                        TAG,
                        format!("the merge record could not be removed: {error}").as_str(),
                    );
                }
                reach_phase(Phase::MergeRecordRemoved)?;
            }
            Err(error) => debug(TAG, error.0.as_str()),
        }
    } else {
        report_stderr.push_str(a_refused_cleanup(record).as_str());
    }
    return Ok(());
}
