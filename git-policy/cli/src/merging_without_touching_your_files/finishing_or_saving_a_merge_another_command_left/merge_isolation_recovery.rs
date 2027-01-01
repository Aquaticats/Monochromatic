//! What:
//!  The entry points that settle a merge another command left open:
//!  the synchronous face when Git reported a failure,
//!  the awaited face a caller hands to another folder,
//!  and recovery of records whose owner is dead.
//! Why:
//!   The merge's own process and recovery both need the same decision from the same evidence;
//!  the awaited body is `merge_isolation_recovery_settle_awaiting.rs`,
//!  and this file keeps the faces that reach it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const action = settleFailedMerge({ place, record, intent });
//! const action2 = await settleFailedMergeAwaiting({ place, record, intent, stderr });
//! ```

/// Running Git for the settle,
/// on the runtime the caller runs on.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// The change one path of a merge makes,
/// kept so the controls of the folder reach the name they had.
#[cfg(test)]
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_changes::Change;
/// The intent record a failed merge is settled from.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
/// Where recovery runs Git.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// What recovery answers when a step refuses.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::{
    MergeRecoveryAction,
    MergeRefusal,
};
/// The awaited body that settles a failed merge.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_settle_awaiting::settle_failed_merge_awaiting;
/// The synchronous faces this file keeps,
/// so the controls of the folder reach the names they had.
#[cfg(test)]
use crate::merging_without_touching_your_files::keeping_every_byte_of_the_persons_own_work_while_the_merge_lands::merge_isolation_take_asides_finish::finish_asides;
#[cfg(test)]
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery_steps::merge_changes;
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// Writing the notices of what recovery did.
use std::io::Write;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Settle a merge that is known not to be running:
/// discard it if it never began,
/// otherwise finish it.
/// Why:
///   The merge's own process calls this when Git reported a failure,
/// and recovery calls it for a dead owner;
/// both need the same decision from the same evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function settleFailedMerge({ place, record, intent }): Promise<MergeRecoveryAction>;
/// ```
pub fn settle_failed_merge(
    place: &RecoveryPlace,
    record: &Path,
    intent: &MergeIntent,
    out: &mut dyn Write,
) -> Result<MergeRecoveryAction, MergeRefusal> {
    return match run_on_runtime(settle_failed_merge_awaiting(place, record, intent, out)) {
        Ok(found) => found,
        Err(refusal) => Err(MergeRefusal {
            error: RecoveryError(format!("{refusal}")),
            began: true,
        }),
    };
}

/// What:
///  The awaited settle of a failed merge as a value a caller of another folder hands on,
///  so the automatic push takes it from its caller and names no merge module.
/// Why:
///   The push of a branch after a landed commit runs in its own folder,
///  and a task of the runtime cannot reach the synchronous face.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const settle = (place, record, intent, out) => settleFailedMergeAwaiting(place, record, intent, out);
/// ```
pub(crate) fn settle_failed_merge_on_a_task<'a>(
    place: &'a RecoveryPlace,
    record: &'a Path,
    intent: &'a MergeIntent,
    out: &'a mut (dyn std::io::Write + Send),
) -> std::pin::Pin<
    Box<dyn std::future::Future<Output = Result<MergeRecoveryAction, MergeRefusal>> + Send + 'a>,
> {
    return Box::pin(settle_failed_merge_awaiting(place, record, intent, out));
}

/// Recovery of records whose owner is dead,
/// alive or unreadable,
/// with its controls in the sibling files `merge_isolation_recovery_tests.rs` declares and lists.
#[cfg(test)]
#[path = "merge_isolation_recovery_tests.rs"]
mod tests;
