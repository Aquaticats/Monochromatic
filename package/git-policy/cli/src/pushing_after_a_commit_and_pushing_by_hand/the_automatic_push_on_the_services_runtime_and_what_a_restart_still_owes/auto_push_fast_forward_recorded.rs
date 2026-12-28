//! What:
//!  Records that a fast-forward of the pushed branch is about to happen,
//!  runs the move,
//!  and settles the record when the branch write failed.
//! Why:
//!   The move of the branch after a published merge writes an intent record first and settles
//!  it after,
//!  so a branch that moved in the instant between Git's checkout and its ref update,
//!  or a service that died there,
//!  leaves the checkout as it was or put back to the moved head,
//!  never half merged.
//!  The checks and the window stay in `auto_push_reconcile_branch_advance.rs`,
//!  and neither file uses the other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = await fastForwardRecorded({ git, branchRef, local, mergeOid }); // undefined when it moved
//! ```

/// The diagnostic log of the wrapper.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Where the landing a run serves writes the step it is inside.
use crate::waits_logs_names_and_checksums_used_everywhere::recording_the_write_the_program_is_stuck_in::current_step_record::CurrentStepRecord;
/// The clock and the identifier a record is written under.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
/// The record that says a fast-forward is about to happen,
/// and the steps that write and remove it.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_install_marker::mark_install_started;
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
    MergeIntent,
    remove_merge_intent,
    write_merge_intent,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_place::RecoveryPlace;
/// The settling of a merge whose owner died.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::MergeRecoveryAction;
/// The awaited settle the command that starts this push hands in.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_recovery_record::SettleAFailedMergeOnATask;
/// The branch move a published merge makes.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::auto_push_reconcile_branch_move::BranchMove;
/// The module's tag and the runner's argument builder.
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::words_and_limits_of_a_reconcile::{
    TAG,
    argv,
};
/// The probe's Git runner and its awaited queries.
use crate::starting_our_own_push_and_clearing_the_locks_before_it::running_one_push_at_a_time::{
    PushGit,
    run_query_awaiting,
};
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;
/// Import the Git context the settle is made with,
/// and the owner a record names.
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::current_transaction_owner;
/// Import the borrowed and owned path types the record is written in.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Git's fast-forward to the published merge,
/// with an intent record written first and settled after,
/// so a branch that moved in the instant between Git's checkout and its ref update,
/// or a service that died there,
/// leaves the checkout as it was or put back to the moved head,
/// never half merged.
/// Why:
///   The owner's rule "Auto merging should never fail."
/// (`SPEC.md`,
/// "Merges and commits never fail"):
/// the person's own merge and the reconcile can both move the same branch,
/// and the loser's checkout must not stay beside a branch that does not hold it.
///  The same record and settling serve the person's merge (`merge_isolation_recovery.rs`),
/// and a record whose owner died is settled by the next wrapper command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = await fastForwardRecorded({ git, branchRef, local, mergeOid }); // undefined when it moved
/// ```
pub(crate) async fn fast_forward_recorded(
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    merge_oid: &str,
    move_branch: &dyn BranchMove,
    settle_failed_merge_on_a_task: SettleAFailedMergeOnATask,
) -> Result<Result<(), String>, SingleFlightError> {
    let git_dir: Option<PathBuf> = {
        let named = run_query_awaiting(git, &argv(&["rev-parse", "--absolute-git-dir"])).await?;
        // Git prints the directory's bytes and ends them with one line break that belongs to no path, so the record is
        //  written in the worktree a path that is not text names and not in a directory made from its text.
        let printed: &[u8] = named
            .stdout
            .strip_suffix(b"\n".as_slice())
            .unwrap_or(named.stdout.as_slice());
        if named.code == Some(0) {
            Some(PathBuf::from(
                crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(printed),
            ))
        } else {
            None
        }
    };
    let mut recorded: Option<(PathBuf, MergeIntent)> = None;
    if let Some(dir) = git_dir.as_deref() {
        recorded = record_merge_intent(dir, git, branch_ref, local, merge_oid);
    }
    let mut marker_failed: Option<PathBuf> = None;
    if let Some((record, _intent)) = recorded.as_ref()
        && let Err(error) = mark_install_started(record.as_path())
    {
        debug(
            TAG,
            &format!("the install marker beside the merge record could not be written: {error}"),
        );
        marker_failed = Some(record.clone());
    }
    if let Some(failed_record) = marker_failed {
        let _removed = remove_merge_intent(failed_record.as_path());
        recorded = None;
    }
    let moved: Result<(), String> = move_branch
        .move_branch(git, branch_ref, local, merge_oid)
        .await?;
    let Some((record, intent)) = recorded else {
        // Without a record the fast-forward runs as it always did, and Git's refusal is the reason.
        return Ok(moved);
    };
    if moved.is_ok() {
        if let Err(error) = remove_merge_intent(record.as_path()) {
            debug(
                TAG,
                &format!("the merge record could not be removed: {error}"),
            );
        }
        return Ok(Ok(()));
    }
    let refusal: String = moved.err().unwrap_or_default();
    let place: RecoveryPlace = RecoveryPlace {
        git: GitContext {
            real_git: git.real_git.clone(),
            overlay: git.environment.clone(),
            global_prefix: Vec::new(),
            common_dir: git_dir.clone(),
            step_record: CurrentStepRecord::nothing(),
        },
        cwd: git.cwd.clone(),
        common_dir: git_dir.clone().unwrap_or_default(),
        git_dir: git_dir.unwrap_or_default(),
    };
    // The settle reads Git, so it is the awaited face: a task can start no child through the synchronous one,
    //  which registers its step's pipes by entering the runtime.
    let mut stderr: std::io::Stderr = std::io::stderr();
    let out: &mut (dyn std::io::Write + Send) = &mut stderr;
    return Ok(
        match settle_failed_merge_on_a_task(
            &place,
            record.as_path(),
            &intent,
            out,
        )
        .await
        {
            Ok(MergeRecoveryAction::Completed) => Ok(()),
            Ok(_) => Err(refusal),
            Err(error) => Err(format!("{refusal} ({})", error.error.0)),
        },
    );
}


/// Write the record that says a fast-forward of the branch is about to happen,
/// or nothing when the record cannot be made.
pub(crate) fn record_merge_intent(
    dir: &Path,
    git: &PushGit,
    branch_ref: &str,
    local: &str,
    merge_oid: &str,
) -> Option<(PathBuf, MergeIntent)> {
    let owner = current_transaction_owner(random_uuid().ok()?.as_str(), now_iso().as_str()).ok()?;
    let intent: MergeIntent = MergeIntent {
        owner,
        repository_root: git.cwd.to_path_buf(),
        target_ref: Some(branch_ref.to_owned()),
        old_oid: local.to_owned(),
        new_oid: merge_oid.to_owned(),
        side_ref: None,
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let record: PathBuf = write_merge_intent(dir, &intent).ok()?;
    return Some((record, intent));
}

/// The worktree's Git directory,
/// by Git's own answer,
/// as exact path bytes.
pub(crate) async fn absolute_git_dir_of(git: &PushGit) -> Result<Option<PathBuf>, SingleFlightError> {
    let named = run_query_awaiting(git, &argv(&["rev-parse", "--absolute-git-dir"])).await?;
    if named.code != Some(0) {
        return Ok(None);
    }
    let printed: &[u8] = named
        .stdout
        .strip_suffix(b"\n".as_slice())
        .unwrap_or(named.stdout.as_slice());
    return Ok(Some(PathBuf::from(
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::paths_as_exact_bytes::os_from_path_bytes(printed),
    )));
}
