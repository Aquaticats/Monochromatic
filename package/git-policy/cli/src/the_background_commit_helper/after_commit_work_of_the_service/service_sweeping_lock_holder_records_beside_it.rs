//! What:
//!  The task of a serving service that sweeps the whole folder of lock-holder records of its repository.
//! Why:
//!  A command's pass reads one bounded window of that folder,
//!  so that no start waits for it,
//!  and a folder that has grown to half a million records becomes small only when somebody reads it all.
//!  The service has time no person waits for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! startSweepingHolderRecords(ownGitDir);
//! ```

/// Import the lowered disk priority.
/// What:
///  A guard that lowers this thread's disk priority until it goes out of scope.
/// Why:
///  A command a person waits for reads the disk first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LoweredIoPriority } from '../../linux_file_and_disk_calls/file_operations_that_never_follow_a_link/idle_io_priority';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::idle_io_priority::LoweredIoPriority;
/// Import the finding of the common Git directory.
/// What:
///  A worktree's own Git directory names the directory all worktrees share.
/// Why:
///  The records live there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commonDirectoryOf } from './common-directory-of-a-git-directory';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::common_directory_of_a_git_directory::common_directory_of;
/// Import the sweep.
/// What:
///  `WholeFolderSweep` begins when a sweep is due and no other one runs,
///  and reads and removes a slice at a time.
/// Why:
///  This file only decides when to look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WholeFolderSweep, type Slice } from './sweeping-every-holder-record';
/// ```
use crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::sweeping_every_holder_record_a_slice_at_a_time::{
    Slice,
    WholeFolderSweep,
};
/// Import the failed-records sweep that reads its folder a bounded slice at a time.
use crate::the_background_commit_helper::after_commit_work_of_the_service::failed_work_records_that_say_why_and_go_in_time::{
    FailedRecordsSweep,
    FailedSlice,
};
/// Import the finished-records sweep that reads its folder a bounded slice at a time.
use crate::the_background_commit_helper::after_commit_work_of_the_service::finished_work_records_that_go_in_time::{
    FinishedRecordsSweep,
    FinishedSlice,
};
/// Import the reading of the clocks finished records are aged on.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
/// Import the name of the file a person states boots in.
/// What:
///  `ENDED_BOOTS_FILE` is that file's name.
/// Why:
///  The log line about records that stay names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENDED_BOOTS_FILE } from './boots-a-person-says-are-over';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::boots_a_person_says_are_over::ENDED_BOOTS_FILE;
/// Import the one read of a test-only switch.
/// What:
///  `test_only_switches` reads a variable only in a build made for tests.
/// Why:
///  A control of the built program shortens the wait with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as testOnlySwitches from './test-only-switches';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches;
/// Import the two writers of the service's log.
/// What:
///  `log` for what happened,
///  `warn` for what went wrong.
/// Why:
///  Nobody watches this task,
///  so its results go to the log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { log, warn } from './service-timing-log-entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::{
    log,
    warn,
};
/// Import the slow job of the blocking pool.
/// What:
///  Runs a function that blocks on the disk on a thread set aside for that.
/// Why:
///  A slice never holds up the thread that answers commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A worker pool's `run(job)`.
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_slow_job_within_the_budget;
/// Import the start of a task on the service's async runtime.
/// What:
///  Starts an async function without waiting for it.
/// Why:
///  Between two slices the task only waits,
///  which holds no thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an async function called without `await`.
/// ```
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime;
/// Import the sorted map.
/// What:
///  `BTreeMap` is a `Map` whose keys come out in order;
///  its sibling `HashMap` has no order.
/// Why:
///  The log names the boots in one order every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Map`.
/// ```
use std::collections::BTreeMap;
/// Import the borrowed and the owned path.
/// What:
///  `Path` is lent,
///  `PathBuf` is owned.
/// Why:
///  The task outlives the call that starts it,
///  so it owns its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import a length of time.
/// What:
///  `Duration` is a span of time.
/// Why:
///  The pauses are stated in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  When the task looks,
///  reads and rests.
///  `Copy` lets the value be handed on without giving it up.
/// Why:
///  A test runs the same task with short times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SweepTimes = { betweenLooks: number; entriesPerSlice: number; betweenSlices: number; betweenSweeps: number; abandonedAfter: number };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct SweepTimes {
    /// How long the task waits before it asks whether a sweep is due,
    /// the first time too.
    pub(crate) between_looks: Duration,
    /// How many entries of the folder one slice reads.
    pub(crate) entries_per_slice: usize,
    /// The pause between two slices.
    pub(crate) between_slices: Duration,
    /// How long after a finished sweep the next one is due.
    pub(crate) between_sweeps: Duration,
    /// How old the note of a running sweep is when its service is taken to have ended.
    /// It decides only where no service holds the note:
    /// a running sweep of this release holds it however old its last word grows.
    pub(crate) abandoned_after: Duration,
}

/// What:
///  The times a serving service uses.
/// Why:
///  An agent chose them for issue 7276,
///  and the owner may veto them.
///  The folder of that issue held 564,775 records:
///  138 slices of 4096,
///  which with five seconds between slices is under half an hour of a service that idles for three hours.
///  A sweep that removes nothing still opens and reads every record,
///  so it is run once a day.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHIPPED_TIMES: SweepTimes = { betweenLooks: 60_000, entriesPerSlice: 4096, betweenSlices: 5_000, betweenSweeps: 86_400_000, abandonedAfter: 600_000 };
/// ```
pub(crate) const SHIPPED_TIMES: SweepTimes = SweepTimes {
    between_looks: Duration::from_secs(60),
    entries_per_slice: 4096,
    between_slices: Duration::from_secs(5),
    between_sweeps: Duration::from_secs(24 * 60 * 60),
    abandoned_after: Duration::from_secs(10 * 60),
};

/// The switch a test build shortens the wait before the first look with,
/// in milliseconds.
pub const LOOK_MILLIS_VARIABLE: &str = "CLI_GIT_TEST_ONLY_HOLDER_SWEEP_LOOK_MILLIS";

/// What:
///  The times of this service:
///  the shipped ones,
///  with the wait before a look replaced where a test build is told to.
/// Why:
///  A control of the built program cannot wait a minute,
///  and a release reads no switch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const times = { ...SHIPPED_TIMES, betweenLooks: override ?? SHIPPED_TIMES.betweenLooks };
/// ```
pub(crate) fn times_of_this_service() -> SweepTimes {
    // What: `SweepTimes` is `Copy`, so this is a copy that may be changed.
    // Why:  Only the one wait differs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const times = { ...SHIPPED_TIMES };
    // ```
    let mut times: SweepTimes = SHIPPED_TIMES;
    // What: `.and_then` chains the reading of the switch with the reading of its number.
    // Why:  A missing or unreadable switch changes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const millis = Number(testSwitch(LOOK_MILLIS_VARIABLE)); if (millis) times.betweenLooks = millis;
    // ```
    if let Some(millis) = test_only_switches::text(LOOK_MILLIS_VARIABLE).and_then(number_of) {
        times.between_looks = Duration::from_millis(millis);
    }
    return times;
}

/// The number a switch's text spells,
/// or nothing.
fn number_of(text: String) -> Option<u64> {
    return text.parse::<u64>().ok();
}

/// How many boots one log line names at most,
/// so a damaged folder cannot fill the log.
const BOOTS_NAMED: usize = 16;

/// What:
///  Start the task for the worktree whose Git directory is `git_dir`,
///  for as long as this service runs.
/// Why:
///  No command waits for it,
///  and every step it takes is safe to cut short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startSweepingHolderRecords(gitDir: string, times: SweepTimes): void
/// ```
pub(crate) fn start_sweeping_holder_records_beside_the_service(
    git_dir: &Path,
    times: SweepTimes,
) {
    let common_dir: PathBuf = common_directory_of(git_dir);
    // What: `async move { ... }` is an async arrow function that takes ownership of what it names.
    // Why:  The task runs on by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // void (async () => { for (;;) { await sleep(betweenLooks); await oneSweep(); } })();
    // ```
    let started = spawn_on_runtime(async move {
        loop {
            // `.await` waits for the timer without blocking a thread.
            tokio::time::sleep(times.between_looks).await;
            sweep_once_if_due(common_dir.as_path(), times).await;
        }
    });
    // What: `.is_none()` asks whether no task came back.
    // Why:  A task that could not be started is said once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (started === undefined) warn('...');
    // ```
    if started.is_none() {
        warn("the lock-holder records are not swept by this service: no task could be started");
    }
}

/// What:
///  Start the task that removes failed work records,
///  a bounded slice at a time with pauses between slices,
///  for as long as this service runs.
/// Why:
///  The first sweep after an installation meets older records,
///  and a slice at a time keeps that disk work off the path a person waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startSweepingFailedRecords(gitDir: string, times: SweepTimes): void
/// ```
pub(crate) fn start_sweeping_failed_records_beside_the_service(
    git_dir: &Path,
    times: SweepTimes,
) {
    let common_dir: PathBuf = common_directory_of(git_dir);
    let started = spawn_on_runtime(async move {
        loop {
            tokio::time::sleep(times.between_looks).await;
            sweep_failed_once(common_dir.as_path(), times).await;
            tokio::time::sleep(times.between_sweeps).await;
        }
    });
    if started.is_none() {
        warn("the failed work records are not swept by this service: no task could be started");
    }
}

/// What:
///  Start the task that removes finished work records,
///  a bounded slice at a time with pauses between slices,
///  for as long as this service runs.
/// Why:
///  The first sweep after an installation meets tens of thousands of old records,
///  and a slice at a time keeps that disk work off the path a person waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startSweepingFinishedRecords(gitDir: string, times: SweepTimes): void
/// ```
pub(crate) fn start_sweeping_finished_records_beside_the_service(
    git_dir: &Path,
    times: SweepTimes,
) {
    let common_dir: PathBuf = common_directory_of(git_dir);
    let started = spawn_on_runtime(async move {
        loop {
            tokio::time::sleep(times.between_looks).await;
            sweep_finished_once(common_dir.as_path(), times).await;
            tokio::time::sleep(times.between_sweeps).await;
        }
    });
    if started.is_none() {
        warn("the finished work records are not swept by this service: no task could be started");
    }
}

/// What:
///  The path of one entry of a directory listing.
/// Why:
///  The sweep sorts each linked worktree's own work directory by that path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entryPath = (entry: DirEntry) => entry.path();
/// ```
fn entry_path(entry: std::fs::DirEntry) -> PathBuf {
    return entry.path();
}

/// What:
///  The work directories whose finished records the sweep reads:
///  the common Git directory's own,
///  and each linked worktree's own Git directory below `worktrees`.
/// Why:
///  A linked worktree queues its work under its own Git directory,
///  so sweeping only the common one leaves its finished records to grow for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workDirectoriesToSweep(commonDir: string): string[]
/// ```
fn work_directories_to_sweep(common_dir: &Path) -> Vec<PathBuf> {
    let mut directories: Vec<PathBuf> = vec![work_directory(common_dir)];
    let folder: PathBuf = common_dir.join("worktrees");
    let Ok(listing) = std::fs::read_dir(folder.as_path()) else {
        return directories;
    };
    let mut linked: Vec<PathBuf> = listing.flatten().map(entry_path).collect();
    linked.sort();
    for admin in linked {
        let Ok(metadata) = std::fs::symlink_metadata(admin.as_path()) else {
            continue;
        };
        if metadata.is_dir() {
            directories.push(work_directory(admin.as_path()));
        }
    }
    return directories;
}

/// What:
///  Sweep the finished records of every work directory of the repository a slice at a time,
///  resting between slices and telling the log what each slice cost.
/// Why:
///  The failed-records sweep pauses the same way,
///  so a large folder never takes the disk in one burst.
///  Linked worktrees have own Git directories whose finished records belong to the same sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sweepFinishedOnce(commonDir: string, times: SweepTimes): Promise<void>
/// ```
async fn sweep_finished_once(
    common_dir: &Path,
    times: SweepTimes,
) {
    for work_dir in work_directories_to_sweep(common_dir) {
        let Some(mut sweep) = FinishedRecordsSweep::begin(work_dir.as_path()) else {
            continue;
        };
        loop {
            let ran = run_a_slow_job_within_the_budget(move || {
                let _quiet: LoweredIoPriority = LoweredIoPriority::lower();
                let slice: FinishedSlice = sweep.slice(
                    times.entries_per_slice,
                    &ClaimTime::read(),
                    SystemTime::now(),
                );
                return (sweep, slice);
            })
            .await;
            let (handed_back, slice) = match ran {
                Ok(pair) => pair,
                Err(error) => {
                    warn(
                        format!("a sweep of finished work records did not finish: {error}")
                            .as_str(),
                    );
                    return;
                }
            };
            sweep = handed_back;
            if slice.entries > 0 || slice.removals > 0 {
                log(format!(
                    "finished work records swept: {} entries, {} opens, {} stats, {} removals",
                    slice.entries, slice.opens, slice.stats, slice.removals
                )
                .as_str());
            }
            if slice.ended {
                break;
            }
            tokio::time::sleep(times.between_slices).await;
        }
    }
    return;
}

/// What:
///  Sweep the failed records of one work directory a slice at a time,
///  resting between slices and telling the log what each slice cost.
/// Why:
///  The holder-records sweep pauses the same way,
///  so a large folder never takes the disk in one burst.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sweepFailedOnce(commonDir: string, times: SweepTimes): Promise<void>
/// ```
async fn sweep_failed_once(
    common_dir: &Path,
    times: SweepTimes,
) {
    let work_dir: PathBuf = work_directory(common_dir);
    let Some(mut sweep) = FailedRecordsSweep::begin(work_dir.as_path()) else {
        return;
    };
    loop {
        let ran = run_a_slow_job_within_the_budget(move || {
            let _quiet: LoweredIoPriority = LoweredIoPriority::lower();
            let slice: FailedSlice = sweep.slice(times.entries_per_slice, SystemTime::now());
            return (sweep, slice);
        })
        .await;
        let (handed_back, slice) = match ran {
            Ok(pair) => pair,
            Err(error) => {
                warn(format!("a sweep of failed work records did not finish: {error}").as_str());
                return;
            }
        };
        sweep = handed_back;
        if slice.entries > 0 || slice.removals > 0 {
            log(format!(
                "failed work records swept: {} entries, {} opens, {} stats, {} removals",
                slice.entries, slice.opens, slice.stats, slice.removals
            )
            .as_str());
        }
        if slice.ended {
            break;
        }
        tokio::time::sleep(times.between_slices).await;
    }
}

/// What:
///  Run one whole sweep,
///  slice by slice,
///  when one is due and no other sweep of the repository runs.
///  `async fn` returns a promise.
/// Why:
///  The pauses between slices leave the disk to others.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sweepOnceIfDue(commonDir: string, times: SweepTimes): Promise<void>
/// ```
async fn sweep_once_if_due(
    common_dir: &Path,
    times: SweepTimes,
) {
    // What: `let Some(..) else` leaves when there is nothing to sweep now.
    // Why:  No sweep is due, another service's sweep runs, or the repository has no record folder.
    //       The sweep holds the note until it is dropped at the end of this function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sweep = WholeFolderSweep.beginIfDue(commonDir, ...); if (!sweep) return;
    // ```
    let Some(mut sweep) =
        WholeFolderSweep::begin_if_due(common_dir, times.between_sweeps, times.abandoned_after)
    else {
        return;
    };
    let mut read: usize = 0;
    let mut removed: usize = 0;
    let mut unjudged: BTreeMap<String, usize> = BTreeMap::new();
    loop {
        sweep.note_running();
        // What: The sweep is moved into the job and handed back with the slice, as a tuple `(a, b)`.
        // Why:  The job runs on another thread, which must own what it uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [sweep, slice] = await runASlowJob(() => [sweep, sweep.slice(limit)]);
        // ```
        let ran = run_a_slow_job_within_the_budget(move || {
            let _quiet: LoweredIoPriority = LoweredIoPriority::lower();
            let slice: Slice = sweep.slice(times.entries_per_slice);
            return (sweep, slice);
        })
        .await;
        let (handed_back, slice) = match ran {
            Ok(pair) => pair,
            Err(error) => {
                warn(
                    format!("a sweep of the lock-holder records did not finish: {error}").as_str(),
                );
                return;
            }
        };
        sweep = handed_back;
        if read == 0 && removed == 0 && (slice.read > 0 || slice.removed > 0) {
            log("a sweep of the lock-holder records begins");
        }
        read += slice.read;
        removed += slice.removed;
        // What: `.entry(boot).or_insert(0)` is the counter of that boot, made at zero when new; `*` writes through it.
        // Why:  Count the records each boot keeps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const boot of slice.unjudged) unjudged.set(boot, (unjudged.get(boot) ?? 0) + 1);
        // ```
        for boot in slice.unjudged {
            *unjudged.entry(boot).or_insert(0) += 1;
        }
        if slice.ended {
            break;
        }
        tokio::time::sleep(times.between_slices).await;
    }
    sweep.note_done();
    // The line that says the sweep ended, with what it read, so the log answers what a sweep cost.
    if read > 0 || removed > 0 {
        log(format!(
            "lock-holder records of ended processes removed: {removed}, records read: {read}"
        )
        .as_str());
    }
    // What: `.iter().take(n)` walks at most the first `n` pairs.
    // Why:  Tell a person which boot keeps records and how to state that it is over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [boot, count] of [...unjudged].slice(0, BOOTS_NAMED)) log(`...`);
    // ```
    for (boot, count) in unjudged.iter().take(BOOTS_NAMED) {
        log(format!(
            "lock-holder records kept because no command can judge them: {count} of boot {boot}; if that boot is over, add the line {boot} to {}",
            common_dir.join(ENDED_BOOTS_FILE).display()
        )
        .as_str());
    }
    return;
}

/// The task run with short times over planted folders.
#[cfg(test)]
#[path = "service_sweeping_lock_holder_records_beside_it_tests.rs"]
mod tests;
