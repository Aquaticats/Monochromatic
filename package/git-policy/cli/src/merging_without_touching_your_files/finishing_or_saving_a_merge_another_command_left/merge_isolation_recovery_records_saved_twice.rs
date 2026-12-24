//! What:
//!  The two records one saved merge can have:
//!  the record written before the look at the checkout,
//!  which names no side ref,
//!  and the saved record that names it.
//! Why:
//!  A save removes the first once the second is durable
//!  (`merge_isolation_apply_save.rs`),
//!  so both stand only where a command was killed between those two steps,
//!  or where an earlier release left them.
//!  Settled one by one they printed the carry's line twice,
//!  made a command wait for a held lock to put back what had never left,
//!  and reported files put back that were never written.
//!  The saved record finishes everything the first one could,
//!  so the first goes before either is settled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const toSettle = planned.filter((entry) => !planned.some((other) => replaces(other, entry)));
//! ```

/// Diagnostics for the log.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The record and its removal.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    remove_merge_intent,
};
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::{
    RecoveryError,
    io_failure,
};
/// Whether a record's owner still runs.
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::OwnerLiveness;
/// `PathBuf` is an owned filesystem path.
use std::path::PathBuf;

/// One record a recovery read,
/// with its path and whether its owner still runs.
pub(crate) type PlannedRecord = (PathBuf, MergeIntent, OwnerLiveness);

/// What:
///  Whether `saved` is the saved record of the very merge `first` records.
/// Why:
///  The save copied the first record and changed only its identifier and its side ref,
///  so the process that wrote it,
///  the time,
///  the worktree,
///  the branch,
///  both commits and the capture are all equal.
///  Two merges never agree on all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const replaces = (saved, first) => !first.sideRef && !!saved.sideRef && sameOwner(saved, first) && sameMerge(saved, first);
/// ```
fn replaces(
    saved: &MergeIntent,
    first: &MergeIntent,
) -> bool {
    return first.side_ref.is_none()
        && saved.side_ref.is_some()
        && first.conflict_paths.is_none()
        && saved.conflict_paths.is_none()
        && saved.owner.owner_pid == first.owner.owner_pid
        && saved.owner.owner_identity == first.owner.owner_identity
        && saved.owner.owner_pid_namespace == first.owner.owner_pid_namespace
        && saved.owner.created_at == first.owner.created_at
        && saved.repository_root == first.repository_root
        && saved.target_ref == first.target_ref
        && saved.old_oid == first.old_oid
        && saved.new_oid == first.new_oid
        && saved.carried == first.carried;
}

/// Whether any of these saved records replaces `first`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneOfThemReplaces = (saved, first) => saved.some((one) => replaces(one, first));
/// ```
fn one_of_them_replaces(
    saved: &[MergeIntent],
    first: &MergeIntent,
) -> bool {
    for one in saved {
        if replaces(one, first) {
            return true;
        }
    }
    return false;
}

/// What:
///  Remove every record a saved record replaces,
///  and answer the records that are left to settle and the ones removed.
/// Why:
///  The two records have one owner,
///  so they are dead together,
///  and a live owner's pair is left as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutTheRecordsASavedRecordReplaced(planned: Planned[]): { kept: Planned[]; removed: Planned[] };
/// ```
pub(crate) fn without_the_records_a_saved_record_replaced(
    planned: Vec<PlannedRecord>,
) -> Result<(Vec<PlannedRecord>, Vec<PlannedRecord>), RecoveryError> {
    let mut saved: Vec<MergeIntent> = Vec::new();
    for (_, intent, _) in &planned {
        if intent.side_ref.is_some() {
            saved.push(intent.clone());
        }
    }
    let mut kept: Vec<PlannedRecord> = Vec::with_capacity(planned.len());
    let mut removed: Vec<PlannedRecord> = Vec::new();
    for (record, intent, liveness) in planned {
        let replaced: bool =
            liveness == OwnerLiveness::Dead && one_of_them_replaces(saved.as_slice(), &intent);
        if !replaced {
            kept.push((record, intent, liveness));
            continue;
        }
        if let Err(error) = remove_merge_intent(record.as_path()) {
            return Err(io_failure("removing", record.as_path(), &error));
        }
        debug(
            "recoverInterruptedMerges",
            format!(
                "{} was removed: the saved record of the same merge stands",
                record.display()
            )
            .as_str(),
        );
        removed.push((record, intent, liveness));
    }
    return Ok((kept, removed));
}

/// Which pairs count as one merge's two records.
#[cfg(test)]
#[path = "merge_isolation_recovery_records_saved_twice_tests.rs"]
mod tests;
