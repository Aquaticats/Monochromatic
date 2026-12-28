//! What:
//!  Settle the record of a round that found the branch moved before it saved or installed its merge,
//!  and answer the round's ending.
//! Why:
//!  The record was written before the branch look;
//!  leaving it behind makes a later command settle a merge
//!  that was never applied,
//!  while the round itself is made again on the new tip.
//!  It sits in its own file below `merge_isolation_apply_stops.rs`,
//!  so that file stays under the line limit and this one names no ending helper of it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function aRoundThatMetAMovedBranch({ place, record, intent, reference, detail }): Bail; // settle, then Again
//! ```

/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The settling of a failed merge.
use crate::merging_without_touching_your_files::finishing_or_saving_a_merge_another_command_left::merge_isolation_recovery::settle_failed_merge;
/// What recovery did for one record.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryAction;
/// The intent record a failed merge is settled from.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::MergeIntent;
/// Where recovery runs Git.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// The command's own ending.
use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::{
    Bail,
    IsolatedMerge,
    refused,
};
/// The failure rendering for a state that cannot be read.
use crate::waits_logs_names_and_checksums_used_everywhere::why_the_engine_failed_and_where_a_policy_runs::messages_as_json_lines::{
    EngineFailureCode,
    render_engine_failure_with_hint,
};
/// The bound on waiting for the index lock.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::MERGE_LOCK_CEILING;
/// The watch on the lock folder and its fallback pause.
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::watching_the_lock_folder::{
    POLL_PAUSE,
    Watch,
};
/// Borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Settle the record of a round that found the branch moved before it saved or installed its merge,
///  and answer the round's ending.
/// Why:
///  The record was written before the branch look;
///  leaving it behind makes a later command settle a merge
///  that was never applied,
///  while the round itself is made again on the new tip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRoundThatMetAMovedBranch({ place, record, intent, reference, detail }): Bail; // settle, then Again
/// ```
pub(crate) fn a_round_that_met_a_moved_branch(
    place: &RecoveryPlace,
    record: &Path,
    intent: &MergeIntent,
    reference: &str,
    detail: &str,
) -> Bail {
    let began: std::time::Instant = std::time::Instant::now();
    let lock: PathBuf = place.git_dir.join("index.lock");
    let mut watch: Option<Watch> = lock.parent().and_then(Watch::on);
    let name: &std::ffi::OsStr = lock.file_name().unwrap_or_default();
    let action: Result<MergeRecoveryAction, _> = loop {
        let settled: Result<MergeRecoveryAction, _> =
            settle_failed_merge(place, record, intent, &mut std::io::stderr());
        let remaining: std::time::Duration = MERGE_LOCK_CEILING.saturating_sub(began.elapsed());
        if !matches!(settled, Ok(MergeRecoveryAction::IndexHeld(_))) || remaining.is_zero() {
            break settled;
        }
        let pause: std::time::Duration = POLL_PAUSE.min(remaining);
        match watch.as_ref() {
            Some(active) => {
                if !active.wait(pause, name) {
                    drop(watch.take());
                    watch = lock.parent().and_then(Watch::on);
                }
            }
            None => std::thread::sleep(pause),
        }
    };
    return match action {
        Ok(
            MergeRecoveryAction::Discarded
            | MergeRecoveryAction::BranchMoved
            | MergeRecoveryAction::SavedBranchMoved
            | MergeRecoveryAction::MergedAgain,
        ) => Bail::Again(String::from(detail)),
        Ok(MergeRecoveryAction::AlreadyLanded | MergeRecoveryAction::Completed) => {
            Bail::Done(IsolatedMerge::Finished {
                code: 0,
                stdout: String::new(),
                stderr: format!(
                    "monochromatic-git-policy-cli: git merge {reference}: the merge is in the branch.\n"
                ),
            })
        }
        Ok(
            MergeRecoveryAction::IndexHeld(_)
            | MergeRecoveryAction::DeferredRefused
            | MergeRecoveryAction::OwnerActive,
        ) => refused(
            2,
            format!(
                "monochromatic-git-policy-cli: git merge {reference}: {detail}; the merge was recorded and nothing of yours was removed. Run any git command again to finish it.\n"
            ),
        ),
        Err(error) => refused(
            2,
            render_engine_failure_with_hint(
                0,
                EngineFailureCode::ContentUnavailable,
                error.error.0.as_str(),
                None,
            ),
        ),
    };
}
