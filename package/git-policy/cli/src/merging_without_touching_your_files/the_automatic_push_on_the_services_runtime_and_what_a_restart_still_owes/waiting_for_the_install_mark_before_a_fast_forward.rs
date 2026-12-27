//! What:
//!  Taking the worktree's install mark for a fast-forward that moves the branch,
//!  and waiting bounded off the runtime's workers for a live merge installing there.
//! Why:
//!  The fast-forward and a command settling saved merges must never work in one worktree at once,
//!  and a merge that holds the mark can move the branch and checkout before it releases it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const guard = await takeTheMarkAwaitingWait(gitDir, ceiling);
//! ```

/// The worktree's install mark,
/// its holder reader,
/// and the bounded wait for it.
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard::{
    GuardWait,
    InstallGuard,
    TakeOutcome,
    install_guard_holder_pid,
    install_guard_path,
    take_install_guard,
};
use crate::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_install_guard_waiting::{
    the_ceiling,
    wait_within,
};
/// The blocking pool that carries the mark and its wait off the runtime's workers.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_job::{
    BlockingJobError,
    run_blocking_job,
};
/// The notice cadence a shortened control wait uses.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence;
/// The fail-closed recovery failure.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::why_a_file_step_failed::RecoveryError;
/// The push query failure a refused step answers with.
use crate::running_the_real_git_program::running_a_push_and_stopping_it_when_it_stalls::one_push_attempt_and_its_failure::SingleFlightError;
/// Fresh names,
/// times,
/// and the owner record a mark names.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::random_names::random_uuid;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
    TransactionOwner,
    current_transaction_owner,
};
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// Turn a refused or failed blocking job into the push query failure the caller reports.
fn blocking_job_error(error: BlockingJobError) -> SingleFlightError {
    return SingleFlightError::Start(std::io::Error::other(error.to_string()));
}

/// What:
///  The reason a fast-forward left the branch and worktree as they were because a merge held the install mark too long.
/// Why:
///  The words name the holder process and the mark's path,
///  so the person knows what to wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `another merge held the worktree's install mark (process ${pid} at ${path}) for ${ms} milliseconds, ...`
/// ```
fn held_mark_reason(
    git_dir: &Path,
    held_for: Duration,
    holder_pid: Option<i64>,
) -> String {
    let holder: String = match holder_pid {
        Some(pid) => format!("process {pid} at {}", install_guard_path(git_dir).display()),
        None => String::from("an unknown holder"),
    };
    return format!(
        "another merge held the worktree's install mark ({holder}) for {} milliseconds, so this fast-forward left the branch and worktree as they were",
        held_for.as_millis()
    );
}

/// What:
///  Take the worktree's install mark for this fast-forward,
///  waiting bounded off the runtime's workers;
///  a held mark at its bound answers the reason that names its holder.
/// Why:
///  One deadline covers the whole wait,
///  so a run of different holders cannot make the wait last past its ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guard = await takeTheMarkAwaitingWait(gitDir, ceiling);
/// ```
pub(crate) async fn take_the_mark_awaiting_wait(
    git_dir: &Path,
    ceiling: Option<Duration>,
) -> Result<Result<InstallGuard, String>, SingleFlightError> {
    let total: Duration = ceiling.unwrap_or_else(the_ceiling);
    let began: Instant = Instant::now();
    let mut holder: Option<i64>;
    loop {
        let take_dir: std::path::PathBuf = git_dir.to_path_buf();
        let taken: Result<TakeOutcome, String> = run_blocking_job(move || {
            let transaction_id: String = match random_uuid() {
                Ok(id) => id,
                Err(error) => return Err(error.0),
            };
            let owner: TransactionOwner =
                match current_transaction_owner(transaction_id.as_str(), now_iso().as_str()) {
                    Ok(found) => found,
                    Err(error) => return Err(error.to_string()),
                };
            return match take_install_guard(take_dir.as_path(), &owner) {
                Ok(outcome) => Ok(outcome),
                Err(error) => Err(error.0),
            };
        })
        .await
        .map_err(blocking_job_error)?;
        let outcome: TakeOutcome = match taken {
            Ok(outcome) => outcome,
            Err(reason) => return Ok(Err(reason)),
        };
        match outcome {
            TakeOutcome::Took(guard) => return Ok(Ok(guard)),
            TakeOutcome::HeldBy(pid) => {
                holder = Some(pid);
            }
        }
        let remaining: Duration = total.saturating_sub(began.elapsed());
        if remaining.is_zero() {
            return Ok(Err(held_mark_reason(git_dir, began.elapsed(), holder)));
        }
        let wait_dir: std::path::PathBuf = git_dir.to_path_buf();
        let waited: (Result<GuardWait, String>, Option<i64>) = run_blocking_job(move || {
            let found: Result<GuardWait, RecoveryError> = wait_within(
                wait_dir.as_path(),
                remaining,
                Cadence::standard(),
                &mut std::io::stderr(),
            );
            let answer: Result<GuardWait, String> = match found {
                Ok(value) => Ok(value),
                Err(error) => Err(error.0),
            };
            return (answer, install_guard_holder_pid(wait_dir.as_path()));
        })
        .await
        .map_err(blocking_job_error)?;
        let (answer, holder_pid) = waited;
        holder = holder_pid.or(holder);
        match answer {
            Err(reason) => return Ok(Err(reason)),
            Ok(GuardWait::Free | GuardWait::Released(_)) => {
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::reach("fast-forward-after-install-mark-wait");
            }
            Ok(GuardWait::StillHeld(_)) => {
                // The holder may have died while the wait ran, and the take clears a dead mark:
                // go round once more, where a live holder still ends at the bound.
            }
        }
    }
}
