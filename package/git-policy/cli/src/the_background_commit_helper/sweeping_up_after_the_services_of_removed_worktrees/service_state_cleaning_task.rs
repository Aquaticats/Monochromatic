//! What:
//!  The task of a serving service that runs a cleaning pass of the state folder every so often.
//! Why:
//!  The folder is cleaned without anybody typing a command,
//!  and no command waits for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! startCleaningBesideTheService(journal, instance);
//! ```

/// What:
///  Import the two places a service's files are in,
///  and the answer to which worktree an instance serves.
/// Why:
///   Every folder is judged by its worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UnitFolders, UnitWorktree, worktreeIsGone, worktreeOf } from '../finding/service_unit_folders';
/// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::{
    UnitFolders,
};
/// What:
///  Import one pass and the limits it runs under.
/// Why:
///   The task runs the shipped limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleaningPass, PassLimits, Pass } from './service_state_cleaning_pass';
/// ```
use crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_state_cleaning_pass::{
    Pass,
    PassLimits,
    cleaning_pass,
};
/// What:
///  Import the start of a task on the service's async runtime.
/// Why:
///   The passes are spaced by a task that only waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an async function called without `await`.
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime;
/// What:
///  Import the running of a slow job on the blocking pool.
/// Why:
///   A pass blocks on the disk and leaves a place of the pool free.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A worker pool's `run(job)`.
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_slow_job_within_the_budget;
/// What:
///  Import a guard that lowers this thread's disk priority until it is dropped.
/// Why:
///   A command a person waits for reads the disk first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LoweredIoPriority } from '../../linux_file_and_disk_calls/file_operations_that_never_follow_a_link/idle_io_priority';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::idle_io_priority::LoweredIoPriority;
/// What:
///  Import the names of the folders the journals are in.
/// Why:
///   The pass lists them,
///  and keeps its place beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JOURNAL_FOLDER, journalOf } from '../log_lines/service_journal_folder_of_an_instance';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_journal_folder_of_an_instance::{
    state_dir_of_journal,
};
/// What:
///  Import the folder of the session's runtime files.
/// Why:
///   Without it no one can tell whether a service runs,
///  and then nothing is cleaned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runtimeDirectoryOfThisSession } from '../reaching_the_service/service_host_of_a_worktree';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::runtime_directory_of_this_session;
/// What:
///  Import the two writers of the service's log.
/// Why:
///   What is kept and what is removed is said there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { log, warn } from '../log_lines/service_timing_log_entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::{
    log,
    warn,
};
/// What:
///  Import Rust's borrowed and owned path types.
/// Why:
///   Folders are lent in and paths are built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Import a length of time and a moment of the wall clock.
/// Why:
///   The pass is spaced out by them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: numbers of milliseconds and Date.
/// ```
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  The limits a serving service uses.
///  `from_secs` makes a `Duration` from a count of seconds.
/// Why:
///   Measured 2026-12-24 on a copy of 19,311 folders of one account:
///  see "What the state folder keeps,
///  and when it goes" in the specification for how long a pass of this size takes.
///  A minute between passes keeps the disk's share of them small,
///  and a day between walks is how soon a folder whose worktree is removed by hand is looked at again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIPPED_LIMITS: PassLimits = { foldersPerPass: 500, betweenPasses: 60_000, betweenRounds: 86_400_000, quietBeforeAFolderWithoutProofGoes: 86_400_000 };
/// ```
const SHIPPED_LIMITS: PassLimits = PassLimits {
    folders_per_pass: 500,
    between_passes: Duration::from_secs(60),
    between_rounds: Duration::from_secs(24 * 60 * 60),
    quiet_before_a_folder_without_proof_goes: Duration::from_secs(24 * 60 * 60),
};

/// What:
///  Starts the task that runs a pass every so often for as long as this service runs.
/// Why:
///   No command waits for it:
///  it starts after the first interval,
///  and each pass is a slow job that reads the disk at idle priority.
///  A process that ends takes the task with it,
///  and every step it takes is safe to cut short.
///  A service started by hand with a journal of another shape,
///  or with no runtime folder,
///  cleans nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startCleaningBesideTheService(journal: string, instance: string): void // a task with a timer
/// ```
pub(crate) fn start_cleaning_beside_the_service(
    journal: &Path,
    instance: &str,
) {
    let Some(state) = state_dir_of_journal(journal, instance) else {
        return;
    };
    let Some(runtime_dir) = runtime_directory_of_this_session() else {
        return;
    };
    let own: String = instance.to_owned();
    // What: `spawn_on_runtime(async move { ... })` starts a task on the service's async runtime, as calling an async
    //       function without awaiting it; `move` hands the task the values it names.
    // Why:  Between two passes the task only waits, which holds no thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void (async () => { for (;;) { await sleep(betweenPasses); await inWorker(aQuietPass); } })();
    // ```
    let started = spawn_on_runtime(async move {
        loop {
            // `.await` waits for the timer without blocking a thread.
            tokio::time::sleep(SHIPPED_LIMITS.between_passes).await;
            // `.clone()` copies the paths, so the job owns its own and the loop keeps these.
            let runtime_of_pass: PathBuf = runtime_dir.clone();
            let state_of_pass: PathBuf = state.clone();
            let own_of_pass: String = own.clone();
            // What: The pass is a job of the blocking pool, among the slow jobs that leave one place of it free.
            // Why:  It blocks on the disk, and a push a person waits for never queues behind it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await runASlowJob(() => aQuietPass(runtimeDir, stateDir, own));
            // ```
            let ran = run_a_slow_job_within_the_budget(move || {
                a_quiet_pass(
                    runtime_of_pass.as_path(),
                    state_of_pass.as_path(),
                    own_of_pass.as_str(),
                );
            })
            .await;
            // `if let Err(error)` runs only when the job did not finish.
            if let Err(error) = ran {
                crate::the_background_commit_helper::sweeping_up_after_the_services_of_removed_worktrees::service_state_cleaning_place::say_failure_once(
                    "passDidNotFinish",
                    format!("a pass over the state folders did not finish: {error}"),
                );
            }
        }
    });
    // `is_none`: the runtime could not take the task.
    if started.is_none() {
        warn("the state folders are not cleaned by this service: no task could be started");
    }
}

/// What:
///  One shipped pass at idle disk priority,
///  with one log line when it removed anything.
/// Why:
///   The priority is the thread's,
///  so it is lowered inside the job and restored when the guard is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aQuietPass(runtimeDir: string, stateDir: string, own: string): void
/// ```
fn a_quiet_pass(
    runtime_dir: &Path,
    state_dir: &Path,
    own: &str,
) {
    let _quiet: LoweredIoPriority = LoweredIoPriority::lower();
    let folders: UnitFolders<'_> = UnitFolders {
        runtime_dir,
        state_dir: Some(state_dir),
    };
    let pass: Pass = cleaning_pass(&folders, Some(own), &SHIPPED_LIMITS, SystemTime::now());
    if !pass.removed.is_empty() {
        log(format!(
            "state folders of gone worktrees removed: {}",
            pass.removed.len()
        )
        .as_str());
    }
}
