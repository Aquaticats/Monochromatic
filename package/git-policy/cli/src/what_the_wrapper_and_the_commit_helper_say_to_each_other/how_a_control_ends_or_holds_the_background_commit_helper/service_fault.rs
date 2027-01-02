//! What:
//!  Test-only fault points of the resident service:
//! `CLI_GIT_TEST_ONLY_SERVICE_FAULT=<point>` ends the service with
//!  `SIGKILL` the moment it reaches the named point of a batch.
//! Why:
//!  The kill tests need a deterministic instant,
//! as the transaction phase markers give the wrapper
//!  (`transaction_phase.rs`).
//! The marker is compiled out of the release executable,
//! so only a build made for a control reads the variable that arms it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (testOnly('CLI_GIT_TEST_ONLY_SERVICE_FAULT') === point) process.kill(process.pid, 'SIGKILL');
//! ```

use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// The named-step holds a control owns,
/// under the short name its callers here use.
/// What:
///  `#[cfg(test)]` keeps it out of a release build,
/// where every `hooks::` call below is compiled out too.
/// Why:
///  A plain `use` names it in this file only;
///  no other file reaches it through this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as hooks from '<waits crate>/service_fault_hooks_test_support';
/// ```
#[cfg(test)]
use monochromatic_waits_logs_and_checksums::stopping_the_program_at_a_named_step_for_tests::service_fault_hooks_test_support as hooks;
/// Environment variable arming one fault point.
pub const FAULT_VARIABLE: &str = "CLI_GIT_TEST_ONLY_SERVICE_FAULT";

/// The instants of a batch at which a kill is tested,
/// in the order a batch reaches them;
/// the three `prestage-*` points are reached by the job that makes the next batch's marker,
/// which runs beside the landing that started it.
pub const FAULT_POINTS: &[&str] = &[
    "after-objects",
    "after-intent",
    PRESTAGE_START,
    PRESTAGE_STAGED,
    PRESTAGE_FLUSHED,
    "after-ref",
    "after-index",
    "before-ack",
];

/// The instant the service starts making the marker of the next batch's index lock,
/// before the marker's file exists.
/// Why:
///  The marker is made while a landing holds the lock,
/// so a kill here leaves the batch's intent and nothing else:
///  the next service settles it and the next commit needs no marker.
pub const PRESTAGE_START: &str = "prestage-start";

/// The instant the marker made ahead exists under its staging name and is recorded for the shutdown that removes it,
/// before its flush.
/// Why:
///  The file is not the lock,
/// so a kill here leaves a file the next service's `remove_dead_staging` collects and no lock
///  that could block a commit.
pub const PRESTAGE_STAGED: &str = "prestage-staged";

/// The instant the marker made ahead is complete and its flush has been asked for,
/// before the landing whose commit may take it can go on.
/// Why:
///  A kill here leaves a complete marker under its staging name and still no lock,
/// which the next service collects by the name it carries.
pub const PRESTAGE_FLUSHED: &str = "prestage-flushed";

/// The instant in the wrapper after the post-commit gate promoted a landed commit's held push into `pending`,
/// and before the wake that would run it:
/// a kill here leaves a push record nothing was told about,
/// so the service has to find it by itself
/// (`service_claim_watch.rs`,
/// `held_push_notices` in `service_handoff.rs`).
/// Named here because the controls of both halves of that promise reach it,
/// and it is inert unless the variable names it.
pub const AFTER_PROMOTE: &str = "after-promote";

/// The instant after a command wrote its verdict into a held push record and before it promoted or forgot that record:
/// a kill here leaves the record saying what the command decided,
/// so a later command settles it from those words instead of waiting for a command that is gone
/// (`transaction_owner.rs`).
pub const AFTER_THE_VERDICT: &str = "after-the-verdict";

/// The instant after `index.lock` was created by exclusive creation
/// (where the filesystem places no file whole) and before its marker is written:
/// a kill here leaves a lock without its marker,
/// as plain Git leaves one.
pub const LOCK_CREATED_UNMARKED: &str = "lock-created-unmarked";

/// The instant after the marker was written into a lock created by exclusive creation,
/// before it is flushed.
pub const LOCK_MARKED_UNSYNCED: &str = "lock-marked-unsynced";

/// What:
///  Ends the process if `point` is the armed one.
/// Why:
///   A kill at a point is the strongest crash a test can name without injecting a system call failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// reach('after-intent')
/// ```
pub fn reach(point: &str) {
    #[cfg(test)]
    hooks::run(point);
    // The armed point a control named, which a release build never reads.
    let armed: Option<String> = monochromatic_waits_logs_and_checksums::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(FAULT_VARIABLE);
    // What:     `.as_deref()` lends the `Option<String>` as an `Option<&str>`: the owned text stays where it is and the
    //           comparison sees a borrowed view of it.
    // Why:      `point` is a `&str`, so the equality compares borrowed text and no copy is made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (armed === point) { ... }
    // ```
    if armed.as_deref() == Some(point) {
        log(format!("test fault at {point}").as_str());
        #[cfg(unix)]
        // SAFETY: `kill` takes no pointers; the process ends itself.
        unsafe {
            libc::kill(libc::getpid(), libc::SIGKILL);
        }
        std::process::exit(137);
    }
}

/// Environment variable arming one stall point,
/// whose value names the point.
/// Why:
///  A fault ends the service at a point,
/// and a hand-over that is merely slow is a state the wrapper's waits have a bound for:
///  only a stall at a point leaves the service alive and the step unfinished,
/// which is what a slow step of a hand-over is.
///  A release build reads neither variable,
/// as it reads no fault point.
pub const STALL_VARIABLE: &str = "CLI_GIT_TEST_ONLY_SERVICE_STALL";

/// Environment variable holding how long the armed stall lasts,
/// in milliseconds.
/// Why:
///  A wait's bound is what a slow step is measured against,
/// so a control that means to pass a bound says how far past it the step goes.
pub const STALL_MILLISECONDS_VARIABLE: &str = "CLI_GIT_TEST_ONLY_SERVICE_STALL_MS";

/// The point of the background sync task where a control holds it before it syncs a batch,
/// a stand-in for a slow disk.
pub const BACKGROUND_SYNCS_HELD: &str = "before-a-batches-syncs";

/// The instant in the service's removal of a handed-over worktree at which the record is claimed
/// and nothing of the worktree has been read yet.
/// Why:
///  A hand-over whose removal is slow holds its record claimed,
/// with nothing deleted,
///  and the worktree and its registration standing exactly as the merge left them,
/// so a control that stalls here meets the state a slow removal leaves
///  without depending on any proof that removal makes
///  (`remove_the_worktree_of` in `worktree_remove_hand_over_service_removal.rs`).
///  A point after those proofs would let a machine's own state decide whether a control ever reached the stall.
pub const WORKTREE_REMOVAL_CLAIMED: &str = "worktree-removal-claimed";

/// What:
///     the named point right after the Git run of a queued removal,
///     before the look at what it left.
/// Why:
///     A test ends the service there to show that a later round finishes the removal.
///     `&str` and not `String`:
///     the name is part of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const WORKTREE_REMOVAL_GIT_ENDED = 'worktree-removal-git-ended';
/// ```
pub const WORKTREE_REMOVAL_GIT_ENDED: &str = "worktree-removal-git-ended";

/// What:
///  Holds the calling step for the armed number of milliseconds if `point` is the armed one.
/// Why:
///   The wrapper's waits have bounds,
/// and a step that is merely slow is not a crash,
/// so the state a bound is measured against is a point held still:
///  the service stays alive,
/// its record stays where it stands,
/// and the step after this one does not begin.
///  The line it prints goes through the service's own log,
/// as a fault's does,
/// and it names the point,
/// so a failing run's evidence says which step was held.
///  Nothing of this function reads a variable in a release build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stall('worktree-removal-claimed') // returns at once unless a control armed this point
/// ```
pub fn stall(point: &str) {
    // What:     `let armed: Option<String> = ...text(STALL_VARIABLE)` asks the one reader every test-only switch of
    //           this crate goes through for the armed point, as a text value: `Option<T>` is the type of a value that
    //           may be absent, and it stands in for TS's `T | undefined`.
    // Why:      A release build answers nothing here, so the `if` below ends the call before any wait exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const armed: string | undefined = testOnlyText('CLI_GIT_TEST_ONLY_SERVICE_STALL');
    // ```
    let armed: Option<String> = monochromatic_waits_logs_and_checksums::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(STALL_VARIABLE);
    // What:     `.as_deref()` lends the `Option<String>` as an `Option<&str>` so the comparison sees borrowed text.
    // Why:      An unarmed stall, or one armed for another point, ends here and changes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (armed !== point) return;
    // ```
    if armed.as_deref() != Some(point) {
        return;
    }
    // What:     The same read of the second switch, `.and_then(...)` turning its text into a number and `.ok()`
    //           throwing away a text that is not one.
    // Why:      A control says how long the stall is, and a value that is not a number is no stall.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const milliseconds: number | undefined = Number.parseInt(testOnlyText('CLI_GIT_TEST_ONLY_SERVICE_STALL_MS') ?? '', 10) || undefined;
    // ```
    let milliseconds: Option<u64> = match monochromatic_waits_logs_and_checksums::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(STALL_MILLISECONDS_VARIABLE) {
        Some(text) => text.parse::<u64>().ok(),
        None => None,
    };
    // What:     `let Some(holding) = milliseconds else { return; }` takes the number out of the `Option` and ends
    //           the call when there is none.
    // Why:      A point armed without a length is no stall: a control that means one says how long it is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (milliseconds === undefined) return;
    // ```
    let Some(holding) = milliseconds else {
        return;
    };
    // What:     `log` is the crate's own logging mechanism, which adds the time the line was written and
    //           writes it to the service's standard error; `{point}` and `{holding}` are the two values above.
    // Why:      A failing run's evidence then says which step was held and for how long, as a fault's line does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // log(`test stall at ${point} for ${holding} ms`);
    // ```
    log(format!("test stall at {point} for {holding} ms").as_str());
    // What:     `std::thread::sleep(Duration::from_millis(...))` stops this thread for the armed length, and
    //           `Duration` is Rust's length of time (its siblings are the whole-second and the whole-minute constructors).
    // Why:      The stall is the step being measured: the caller goes on only after it, so the record stays where it is.
    // Gotcha:   This holds the whole service thread, not one job: the service's other work waits behind it, which is
    //           what a slow step of a service that runs its removals one at a time does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await new Promise((resolve) => setTimeout(resolve, holding));
    // ```
    std::thread::sleep(std::time::Duration::from_millis(holding));
}

/// What:
///  Says that a step of a landing happened,
/// for a control that checks the order of durable steps.
/// Why:
///   A directory sync cannot be seen from outside the process,
/// so a control reads the order the landing reports;
/// the release executable keeps nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// note('sync-index-dir')
/// ```
pub fn note(event: &str) {
    #[cfg(test)]
    hooks::record(event);
    #[cfg(not(test))]
    let _unused: &str = event;
}

/// What:
///  Whether a control made the step at `point` fail.
/// Why:
///   A landing whose index update fails after the branch moved is the case recovery exists for,
/// and Git cannot be made to fail there on demand.
/// A control names the point;
/// the release executable never fails a step this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (fails('build-index')) return false
/// ```
pub fn fails(point: &str) -> bool {
    #[cfg(test)]
    return hooks::failing(point);
    #[cfg(not(test))]
    return {
        let _unused: &str = point;
        false
    };
}

/// Environment variable naming a directory in which the service leaves one file for each commit request it has queued.
pub const QUEUED_DIRECTORY_VARIABLE: &str = "CLI_GIT_TEST_ONLY_SERVICE_QUEUED_DIRECTORY";

/// What:
///  A character as one that may sit in a file name:
/// ASCII letters and digits stay,
/// anything else becomes an underscore.
/// Why:
///  `queued` names a marker file after a request identity,
/// which must not name a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileNameCharacter = (c: string) => /[A-Za-z0-9]/.test(c) ? c : '_';
/// ```
fn file_name_character(character: char) -> char {
    return if character.is_ascii_alphanumeric() {
        character
    } else {
        '_'
    };
}

/// What:
///  Leaves a file named for request `id` in the directory the variable names,
/// when it is armed.
/// Why:
///   A control that sends requests in a set order needs to know that the service holds one before it sends the next;
/// a pause of its own can only guess.
/// The file appears after the request is in the queue,
/// so what the control sees is the service's own state.
/// Only the explicit variable arms it,
/// as with the fault points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (process.env.CLI_GIT_TEST_ONLY_SERVICE_QUEUED_DIRECTORY) writeFile(join(dir, safe(id)), '')
/// ```
pub fn queued(id: &str) {
    // The directory a control reads the queue from, which a release build never reads.
    let Some(directory) = monochromatic_waits_logs_and_checksums::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::value(QUEUED_DIRECTORY_VARIABLE)
    else {
        return;
    };
    let name: String = id.chars().map(file_name_character).collect();
    let path: std::path::PathBuf = std::path::Path::new(&directory).join(format!("queued-{name}"));
    if let Err(error) = std::fs::write(&path, b"") {
        warn(
            format!(
                "cannot leave the queued-request file {}: {error}",
                path.display()
            )
            .as_str(),
        );
    }
}

/// How many holding tasks the switch puts on the shared runtime:
/// the most workers a service's runtime has (`SERVICE_WORKER_CAP`,
/// `service_main.rs`).
const HELD_WORKERS: usize = 4;

/// Environment variable holding,
/// in milliseconds,
/// how long the workers of the service's shared runtime are held from the moment a commit request is queued.
pub const HELD_WORKERS_VARIABLE: &str = "CLI_GIT_TEST_ONLY_SERVICE_HELD_WORKERS_MS";

/// What:
///  Holds the calling thread for `milliseconds`.
///  `u64` (not `u32` or `i64`) is what `Duration::from_millis` takes.
/// Why:
///  A step that waits on a disk holds its thread in the same way,
///  and this is the whole of what a control needs of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, milliseconds);
/// ```
fn hold_this_thread(milliseconds: u64) {
    std::thread::sleep(std::time::Duration::from_millis(milliseconds));
}

/// What:
///  Puts one holding task per worker on the service's shared runtime,
///  when the variable arms it.
/// Why:
///  It stands for disk work that holds every worker of that runtime,
///  which is the state of issue 7306:
///  a control then reads whether the commit is still waited for and lands.
///  A release build never reads the variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const worker of workers) worker.postMessage({ holdFor: milliseconds });
/// ```
pub(crate) fn hold_the_workers() {
    // What: `let Some(text) = ... else { return; }` takes the variable's text out of the `Option` and ends the call
    //       when it is not set.
    // Why:  Every run but the control's ends here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text === undefined) return;
    // ```
    let Some(text) = monochromatic_waits_logs_and_checksums::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(HELD_WORKERS_VARIABLE) else {
        return;
    };
    // What: `text.parse::<u64>()` reads the text as a whole number; `let Ok(..) else` ends on any other text.
    // Why:  A value that is not a number holds nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isInteger(milliseconds)) return;
    // ```
    let Ok(milliseconds) = text.parse::<u64>() else {
        return;
    };
    log(format!("test holds {HELD_WORKERS} workers for {milliseconds} ms").as_str());
    // What: `for _ in 0..workers` runs the block once for each worker number below the bound; `async move` is the task that takes the number
    //       with it, and `_started` keeps the handle without waiting for it.
    // Why:  One task holds one worker, so as many tasks as workers hold them all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < workers; i++) void holdOneWorker(milliseconds);
    // ```
    for _ in 0..HELD_WORKERS {
        let _started = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
            hold_this_thread(milliseconds);
        });
    }
}

/// Environment variable pinning the number the service counts its batches from,
/// in place of the clock reading it starts from.
pub const FIRST_BATCH_VARIABLE: &str = "CLI_GIT_TEST_ONLY_SERVICE_FIRST_BATCH";

/// What:
///  The number the variable pins the service's batch count to,
/// when it is armed with a number.
/// Why:
///   Two services that share a journal count from clock readings,
/// which are equal only by chance;
/// a control that needs them equal pins both.
/// Only the explicit variable arms it,
/// as with the fault points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pinned = Number(process.env.CLI_GIT_TEST_ONLY_SERVICE_FIRST_BATCH) // undefined when unset or not a number
/// ```
pub fn pinned_first_batch() -> Option<u64> {
    return match monochromatic_waits_logs_and_checksums::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(FIRST_BATCH_VARIABLE) {
        Some(text) => text.parse::<u64>().ok(),
        None => None,
    };
}
