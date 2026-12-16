//! What:
//! Runs a child process and collects its output within a time bound,
//! with everything the child started contained in a delegated control group.
//! Why:
//! The owner's rule of 2026-11-03 is "nothing should ever wait forever or indefinitely".
//! Round 8 (contract `doc/planning/cargo-shadow-guarantees.md`):
//! the child runs as `systemd-run --user --scope --unit=<name> --property=Delegate=yes --collect -- <program>`,
//! so the manager puts it in a scope of its own (`control_group.rs`) and no thread of this program is ever moved between groups;
//! the scope's record is forced to disk before the program starts;
//! at the bound,
//! and after a normal exit,
//! the direct child is killed and reaped,
//! the scope is killed,
//! and the run waits for the kernel's own statement that no thread is left (`populated 0`) or for the verified absence of the
//! scope.
//! A call that returns `Ok` has that statement,
//! and every failure after the program started that cannot show it is `NotQuiescent`.
//! Where no scope can be had (no user manager,
//! no cgroup v2,
//! an older kernel),
//! the child runs in a process group of its own,
//! a one-line notice names the missing capability,
//! the journal records `pgroup starting` before the start and the group after,
//! and no quiescence is claimed for what leaves the process group:
//! a recovery of such a journal waits for an acknowledgement.
//! Output is returned only when it is complete:
//! a prefix is an error (review finding 4c F4).
//! The limit:
//! a process that is held in an uninterruptible wait cannot be killed,
//! and that is `NotQuiescent`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bounded-run.ts
//! export function outputWithin(command: Command, input: Buffer | undefined, bound: Bound): Output  // throws RunError
//! ```

/// What:
/// `use crate::bounded_io::{collect, feed};` imports the two pipe workers:
/// one drains a descriptor into a list,
/// one writes a list into a descriptor.
/// Why:
/// Both run on their own threads and both stop when the cancel flag is set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { collect, feed } from 'crate/bounded_io';
/// ```
use crate::bounded_io::{
    collect,
    feed,
};
/// What:
/// `use rustix::process::Pid;` imports the operating system's process id type.
/// Why:
/// The descriptor that wakes the wait when the child ends is opened from the child's process id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a number
/// ```
use rustix::process::Pid;
/// What:
/// `use std::io;` imports the standard library's input/output module so this file can name it unqualified.
/// Why:
/// The failure of a pipe,
/// of a start and of a wait are all reported as the I/O variant of the run's error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // an I/O failure is an ordinary thrown Error in TS
/// ```
use std::io;
/// What:
/// `use std::os::fd::OwnedFd;` imports the owning descriptor type (its siblings are `BorrowedFd`,
/// a view,
/// and `RawFd`,
/// the bare number).
/// Why:
/// The three pipes of the child are handed to the readers that own them until the run ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node closes a stream descriptor when the stream is closed
/// ```
use std::os::fd::OwnedFd;
/// What:
/// `use std::process::{Child, Command, ExitStatus, Output, Stdio};` imports the child handle,
/// the command builder,
/// the status it exits with,
/// the collected output and the choice of a standard stream.
/// Why:
/// The whole file is one call that starts a command and answers its output,
/// and every one of those five is named on the way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildProcess, spawn } from 'node:child_process';
/// ```
use std::process::{
    Child,
    Command,
    ExitStatus,
    Output,
    Stdio,
};
/// What:
/// `use std::rc::Rc;` imports the reference-counted pointer type (its sibling `Arc` is the one that is safe to share between threads).
/// Why:
/// The state of the open scope is shared with the containment inside one thread only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // every object reference in TS is shared and counted by the garbage collector
/// ```
use std::rc::Rc;
/// What:
/// `use std::sync::Arc;` imports the atomically counted pointer type (its sibling `Rc` counts without atomics,
/// for one thread only).
/// Why:
/// The cancel flag is read by the pipe workers on other threads,
/// so the count must be atomic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // shared object references in TS need no count
/// ```
use std::sync::Arc;
/// What:
/// `use std::sync::atomic::AtomicBool;` imports a boolean that threads may set and read.
/// Why:
/// The cancel flag stops the pipe workers when the run ends,
/// however it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cancelled = false; // single-threaded in Node
/// ```
use std::sync::atomic::AtomicBool;
/// What:
/// `use std::sync::mpsc::{Receiver, RecvTimeoutError};` imports the receiving end of a channel and the error a bounded receive answers.
/// Why:
/// Each output worker answers once through one channel,
/// and the input writer answers whether it took everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a Promise with Promise.race against a timer
/// ```
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
};
/// What:
/// `use std::time::{Duration, Instant};` imports a span of time and a reading of the monotonic clock (sibling of `Instant`:
/// `SystemTime`,
/// the wall clock,
/// which can jump).
/// Why:
/// The deadline of one call is computed from the moment it starts,
/// on a clock that never jumps back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() and a number of milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
/// `use crate::bounded_run_progress::ProgressWait;` imports the watcher that reads the process tree's signs of work.
/// Why:
/// A call that ends only for a hang needs the quiet window's clock beside the child wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProgressWait } from './bounded-run-progress.ts';
/// ```
use crate::bounded_run_progress::ProgressWait;

/// The choice of a containment,
/// re-exported for the controls that plan one by hand,
/// and used by the fallback module's `run_bounded`.
#[cfg(test)]
pub(crate) use crate::bounded_run_containment::contain;
/// The items that only the tests of the bounded run use.
#[cfg(test)]
pub(crate) use crate::bounded_run_containment::weaker_notice;
/// The containment of a run:
/// its choice,
/// start and stop (split out of the bounded run module).
pub(crate) use crate::bounded_run_containment::{
    CancelOnDrop,
    Containment,
    finished,
    lose,
    open_pidfd,
    settle,
    start_contained,
    wait_for_exit,
};
/// The end of a run:
/// its containment stopped and its scope unit retired (split out of the containment module).
pub(crate) use crate::bounded_run_end::{
    fail_started,
    stop_everything,
};

/// The write of one containment record (split out of the bounded run module).
pub(crate) use crate::bounded_run_record_writes::{
    append_record,
    append_record_with,
};

/// The cache of the control group route (split out of the bounded run module).
#[cfg(not(test))]
pub(crate) use crate::bounded_run_route_cache::find_route;
/// The test-only items of the same module.
#[cfg(test)]
pub(crate) use crate::bounded_run_route_cache::{
    RouteCache,
    find_route,
    use_route_settings_for_test,
};

/// The bound one call must finish within and the error that says which it did not meet.
mod bound_and_error;
/// The open scope of one run as this process remembers it.
mod scope;

/// What one bounded call is allowed and how it fails (split out of this module).
pub use self::bound_and_error::{
    Bound,
    ROUTE_REFUSED_OPENING,
    RunError,
};
/// The tests of a call's bound as the deadline its scope is given.
/// `#[path]` keeps the file beside this one,
/// so the module's own list stays a list of subjects.
#[cfg(test)]
#[path = "bounded_run/bound_and_error_tests.rs"]
mod bound_and_error_tests;
/// The mark that a run's writers may remain,
/// set by a test (split out of this module).
#[cfg(test)]
pub use self::scope::mark_scope_lost_for_test;
/// The open scope of one run and the command a timed-out run repeats (split out of this module).
pub use self::scope::{
    RunScope,
    rerun_text,
    set_rerun,
};
/// The innermost open scope of this thread and the state it remembers (split out of this module).
pub(crate) use self::scope::{
    ScopeState,
    current_scope,
};
/// The run of one call,
/// with the fallback a refused scope deadline ends it in (split out of this module).
pub(crate) use crate::bounded_run_fallback::run_bounded;
/// The hook a test puts right after the launcher was spawned (split out of this module).
#[cfg(test)]
use crate::bounded_run_trace_and_hooks::AFTER_LAUNCH_HOOK;
/// The route a test makes the host look like one that lacks a capability with (split out of this module).
#[cfg(test)]
pub(crate) use crate::bounded_run_trace_and_hooks::ROUTE_OVERRIDE;
/// The hook a test puts inside the start of a run (split out of this module).
#[cfg(test)]
pub(crate) use crate::bounded_run_trace_and_hooks::START_HOOK;
/// The hook a test puts after the program started,
/// and the trace it reads (split out of this module).
#[cfg(test)]
use crate::bounded_run_trace_and_hooks::STARTUP_HOOK;
/// The notice gate,
/// the trace reader and the hooks a test drives (split out of this module).
#[cfg(test)]
pub(crate) use crate::bounded_run_trace_and_hooks::{
    NOTICE_ENTERED,
    NOTICE_GATE,
    after_launch_for_test,
    on_start_for_test,
    on_startup_for_test,
    take_trace_for_test,
    trace_text,
};
/// The trace of a run and the weaker path's notice gate (split out of this module).
pub(crate) use crate::bounded_run_trace_and_hooks::{
    WEAKER_NOTICE_GIVEN,
    trace,
};
/// How often the child is asked whether it has ended.
/// Delegated pick under the owner's "Pick options as if I had picked them and invite veto when I say I'm back"
/// (handover "Picks made under the owner's delegation"),
/// veto open:
/// 10 ms keeps the latency of a finished command far under any human-visible delay
/// while costing one `wait` system call per interval.
pub(crate) const POLL_INTERVAL: Duration = Duration::from_millis(10);

/// How long the direct child is given to be reaped after it was killed.
/// Delegated pick under the owner's "Pick options as if I had picked them and invite veto when I say I'm back"
/// (handover "Picks made under the owner's delegation"),
/// veto open:
/// a killed process is reaped within milliseconds unless it is in an uninterruptible wait,
/// which no bound can fix;
/// the kill of a control group and its `populated 0` took 1 ms to 5 ms in the probes of 2026-11-04
/// (`doc/planning/cargo-shadow-update.md`,
/// "Round 7:
/// control group probes"),
/// so 5 s is a thousand times that.
pub(crate) const REAP_BOUND: Duration = Duration::from_secs(5);

/// How long the control group is given to become unpopulated after it was killed.
/// Delegated pick under the owner's "Pick options as if I had picked them and invite veto when I say I'm back"
/// (handover "Picks made under the owner's delegation"),
/// veto open,
/// with the measurement of `REAP_BOUND` beside it:
/// 1 ms to 5 ms in the probes,
/// 5 s as the bound that ends the wait for a member that cannot be killed.
pub(crate) const QUIESCE_BOUND: Duration = Duration::from_secs(5);

/// How long the stop of a scope goes on waiting past `QUIESCE_BOUND` while every member it lists has the stop pending
/// and is in an uninterruptible disk wait,
/// and the point at which it refuses instead.
/// The owner's answer of 2026-11-29 chose that rule
/// (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
/// "How long `cargo-shadow`'s stop waits for a killed unit's members"),
/// and said "The ceiling is measured before it is written."
/// What the figure rests on,
/// each a measurement on this machine:
/// the kernel's own detector reported two guest threads "blocked for more than 123 seconds"
/// at 2026-11-22T20:55:27-05:00,
/// both inside ZFS's intent log
/// (`doc/troubleshooting/desktop-freezes-while-many-agent-runs-thrash-zram-swap.md`,
/// "The kernel's own 'blocked for more than' lines");
/// two git steps the kernel held were measured at 37,153 ms and 47,978 ms on 2026-11-11
/// (`doc/troubleshooting/sigkill-does-not-end-a-process-in-uninterruptible-sleep.md`,
/// workaround 1);
/// and a single `linkat` on this machine's pool waited 31.1 s on 2026-11-29
/// (`doc/troubleshooting/openzfs-linkat-of-an-unnamed-temporary-file-waits-for-a-transaction-group-sync-so-qt-programs-stall-when-they-save.md`,
/// the run stamped 2026-11-29T22:03:56-05:00).
/// So five minutes is 2.4 times the longest wait the kernel's own record holds,
/// and 6.25 times the longer of the two holds measured for `git-policy`'s scratch commit,
/// which is the same wait for the same kernel behaviour;
/// it is also the figure this repository already ships for that wait
/// (`package/git-policy/cli/src/native/service/wait_ceilings.rs`,
/// `SCRATCH_COMMIT_STEP_STALL_CEILING`,
/// 6.2 times that hold),
/// so two tools that meet one kernel behaviour rest on one figure.
/// The 123 s is a lower bound and not the worst stall:
/// the kernel's detector fires first at 120 s of a blocked task
/// (`/proc/sys/kernel/hung_task_timeout_secs` read 120 on this machine at 2026-11-30T06:51:59-05:00),
/// so no shorter wait can appear in its journal at all,
/// which is why the ceiling leaves room above the figure it rests on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STALL_CEILING = 300_000; // 5 minutes, counted from the start of the stop
/// ```
pub(crate) const STALL_CEILING: Duration = Duration::from_secs(300);

/// How often the stop says on standard error that it is still waiting for members the kernel is holding.
/// Delegated pick under the owner's "Pick options as if I had picked them and invite veto when I say I'm back"
/// (handover "Picks made under the owner's delegation"),
/// veto open:
/// the owner's answer says "says so every few seconds",
/// and this is the same span as the bound before it,
/// so the reader of the lines has one pace and not two;
/// the lines are told apart by the time they state,
/// not by how often they come.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STALL_NOTICE_INTERVAL = 5_000; // one line every five seconds
/// ```
pub(crate) const STALL_NOTICE_INTERVAL: Duration = Duration::from_secs(5);

/// How long the output workers are given to report once every writer is gone.
/// Delegated pick under the owner's "Pick options as if I had picked them and invite veto when I say I'm back"
/// (handover "Picks made under the owner's delegation"),
/// veto open:
/// with every writer gone the pipes are at their end at once,
/// so this only needs to cover the scheduling of the worker threads;
/// the largest output (`cargo metadata` of this repository) drains in well under it.
pub(crate) const READER_GRACE: Duration = Duration::from_secs(2);

/// What:
/// `fn run_after_launch_hook(pid: u32)` runs the pending-launcher hook,
/// if any.
/// Why:
/// The production build has no hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runAfterLaunchHook(pid: number): void
/// ```
pub(crate) fn run_after_launch_hook(pid: u32) {
    #[cfg(test)]
    if let Some(hook) = AFTER_LAUNCH_HOOK.with(|slot| {
        return slot.borrow().clone();
    }) {
        hook(pid);
    }
    #[cfg(not(test))]
    let _ = pid;
}

/// What:
/// `pub fn output_within(command, input, bound) -> Result<Output, RunError>` runs the command,
/// feeds it `input`,
/// and returns its complete output,
/// or an error naming what was running.
/// Why:
/// Every external process of cargo-shadow runs through here,
/// so nothing waits forever and nothing is left running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function outputWithin(command: Command, input: Buffer | undefined, bound: Bound): Output  // throws RunError
/// ```
pub fn output_within(
    command: &mut Command,
    input: Option<&[u8]>,
    bound: &Bound,
) -> Result<Output, RunError> {
    return run_bounded(command, input, bound, false, None);
}

/// What:
/// `pub(crate) fn output_within_until_no_sign_of_work(command, input, bound, quiet)` runs the command with `bound.limit` as its ceiling
/// and ends it early only when its process tree shows no sign of work for `quiet`.
/// Why:
/// The Git calls before a command are ended for a hang and not for taking long (issue 6555).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputWithinUntilNoSignOfWork(command: Command, input: Buffer | undefined, bound: Bound, quietMs: number): Output
/// ```
pub(crate) fn output_within_until_no_sign_of_work(
    command: &mut Command,
    input: Option<&[u8]>,
    bound: &Bound,
    quiet: Duration,
) -> Result<Output, RunError> {
    return run_bounded(command, input, bound, false, Some(quiet));
}

/// What:
/// `pub(crate) fn output_within_until_no_sign_of_work_clean_environment(command, input, bound, quiet)` is the same for a command
/// whose environment was cleared and rebuilt.
/// Why:
/// `git var` runs with a cleared environment and is one of the Git calls this rule covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function outputWithinUntilNoSignOfWorkCleanEnvironment(command: Command, input: Buffer | undefined, bound: Bound, quietMs: number): Output
/// ```
pub(crate) fn output_within_until_no_sign_of_work_clean_environment(
    command: &mut Command,
    input: Option<&[u8]>,
    bound: &Bound,
    quiet: Duration,
) -> Result<Output, RunError> {
    return run_bounded(command, input, bound, true, Some(quiet));
}

/// What:
/// `pub fn output_within_clean_environment(command, input, bound) -> Result<Output, RunError>` is `output_within` for a command
/// whose environment was cleared (`env_clear`) and rebuilt from the variables set on it.
/// Why:
/// A cleared environment cannot be read back from a `Command`,
/// and the scope launcher must still reach the manager with the caller's variables,
/// so the caller says so and the program is started through `env --ignore-environment`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function outputWithinCleanEnvironment(command: Command, input: Buffer | undefined, bound: Bound): Output  // throws RunError
/// ```
pub fn output_within_clean_environment(
    command: &mut Command,
    input: Option<&[u8]>,
    bound: &Bound,
) -> Result<Output, RunError> {
    return run_bounded(command, input, bound, true, None);
}

/// What:
/// `fn configure_stdio(command: &mut Command, has_input: bool)` pipes the standard streams of a command.
/// Why:
/// Each path configures the command it is about to start:
/// the weaker path its own command,
/// and the scope path the launcher that becomes the marker and then the command.
/// The scope path configures no stream of the caller's command,
/// because a scope start's mark is given the lowest free number from 3 to 9 and the pipes a run makes take numbers of their own:
/// four of them made before that choice took four numbers of the range,
/// so a caller holding the rest left the start with no mark
/// (issue 6879).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configureStdio(command: Command, hasInput: boolean): void
/// ```
pub(crate) fn configure_stdio(
    command: &mut Command,
    has_input: bool,
) {
    command
        .stdin(if has_input {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
}

/// What:
/// `pub(crate) struct OneAttempt` is what one run of the command leaves:
/// the output it answered with,
/// and what its start shows about whether the command itself began.
/// Why:
/// A run's words are not evidence about the process that wrote them (`crate::scope_start_mark`),
/// so the two travel together and no caller can read the output as proof of what happened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface OneAttempt { output: Output; start: StartVerdict }
/// ```
pub(crate) struct OneAttempt {
    /// What the command and its launcher wrote,
    /// and how it ended.
    pub(crate) output: Output,
    /// Whether that run's start shows the command begin.
    pub(crate) start: crate::scope_start_mark::StartVerdict,
}

/// What:
/// `pub(crate) fn run_once(command, input, bound, clean_environment, containment) -> Result<OneAttempt, RunError>` is one run of the
/// command inside the containment it is handed.
/// Why:
/// See `run_bounded`,
/// which calls it once for the scope this host can give,
/// and once more in a process group of its own when the manager refused the scope's deadline.
/// It reads the scope's start mark after the output is complete,
/// because the channel ends when every process that could write on it is gone,
/// which is the moment the launcher's own end is already known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runOnce(command: Command, input: Buffer | undefined, bound: Bound, cleanEnvironment: boolean, quietMs: number | undefined, containment: Containment): OneAttempt  // throws RunError
/// ```
pub(crate) fn run_once(
    command: &mut Command,
    input: Option<&[u8]>,
    bound: &Bound,
    clean_environment: bool,
    quiet: Option<Duration>,
    containment: &Containment,
) -> Result<OneAttempt, RunError> {
    let scope: Option<Rc<ScopeState>> = current_scope();
    let deadline: Instant = Instant::now() + bound.limit;
    // The manager's own end for this call's scope, derived from the bound and the waits of the run's own stop.
    let runtime_max: Duration = bound.scope_runtime_max();
    // What:     `cancel` is the flag the pipe workers of this run look at, made before the child so the mark's worker has it too.
    // Why:      The mark is read by the same worker that reads any other pipe of the run, and a run that ends early must leave no
    //           worker behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cancel = new AbortController()
    // ```
    let cancel: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let (mut child, start): (Child, crate::scope_start_mark::ScopeStartMark) = match start_contained(
        command,
        containment,
        scope.as_ref(),
        input.is_some(),
        clean_environment,
        runtime_max,
        Arc::clone(&cancel),
    ) {
        Ok(started) => started,
        Err(error) => {
            // Nothing was started (the launcher could not be spawned or the record could not be written): the scope will never be made.
            settle(containment, &scope);
            return Err(error);
        }
    };
    // What: `progress` is the watcher of the tree when the caller asked for a quiet window, and `None` for a wall-clock bound.
    // Why: it starts under the PID of the program this run started, and reads that program and everything below it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const progress = quietMs === undefined ? undefined : new ProgressWait(child.pid, quietMs);
    // ```
    let mut progress: Option<ProgressWait> =
        quiet.map(|window| return ProgressWait::start(child.id(), window));
    // A test decides here, after the program has started, whether the completion of the startup fails (certification group 2).
    #[cfg(test)]
    if let Some(hook) = STARTUP_HOOK.with(|slot| {
        return slot.borrow().clone();
    }) && hook()
    {
        return Err(fail_started(
            containment,
            &mut child,
            &scope,
            bound,
            RunError::Io(io::Error::other("injected failure to complete the startup")),
        ));
    }
    let _cancel_on_exit: CancelOnDrop = CancelOnDrop(Arc::clone(&cancel));
    let writer: Option<Receiver<io::Result<()>>> = match (input, child.stdin.take()) {
        (Some(bytes), Some(stdin)) => Some(feed(
            OwnedFd::from(stdin),
            bytes.to_vec(),
            Arc::clone(&cancel),
        )),
        _ => None,
    };
    let (Some(stdout_handle), Some(stderr_handle)) = (child.stdout.take(), child.stderr.take())
    else {
        return Err(fail_started(
            containment,
            &mut child,
            &scope,
            bound,
            RunError::Io(io::Error::other("no standard output or error pipe")),
        ));
    };
    let stdout = collect(OwnedFd::from(stdout_handle), Arc::clone(&cancel));
    let stderr = collect(OwnedFd::from(stderr_handle), Arc::clone(&cancel));
    // A descriptor that becomes readable when the child ends, so the wait wakes at the exit instead of at the next poll.
    let exit_watch: Option<OwnedFd> =
        Pid::from_raw(i32::try_from(child.id()).unwrap_or(0)).and_then(open_pidfd);
    let status: ExitStatus = loop {
        match child.try_wait() {
            Ok(Some(found)) => break found,
            Ok(None) => {}
            Err(error) => {
                return Err(fail_started(
                    containment,
                    &mut child,
                    &scope,
                    bound,
                    RunError::Io(error),
                ));
            }
        }
        let now: Instant = Instant::now();
        if let Some(watch) = progress.as_mut()
            && let Some(detail) = watch.quiet_stop(now)
        {
            let timed_out: RunError = RunError::TimedOut {
                what: bound.what.clone(),
                limit: watch.quiet_window(),
                rerun: bound.rerun.clone(),
                waited_for: Some(detail),
            };
            return Err(fail_started(
                containment,
                &mut child,
                &scope,
                bound,
                timed_out,
            ));
        }
        if now >= deadline {
            let waited_for: Option<String> = progress
                .as_ref()
                .map(|watch| return watch.ceiling_detail(now, bound.limit));
            let timed_out: RunError = RunError::TimedOut {
                what: bound.what.clone(),
                limit: bound.limit,
                rerun: bound.rerun.clone(),
                waited_for,
            };
            return Err(fail_started(
                containment,
                &mut child,
                &scope,
                bound,
                timed_out,
            ));
        }
        let wake: Instant = progress
            .as_ref()
            .map_or(deadline, |watch| return watch.next_wake(deadline));
        wait_for_exit(
            exit_watch.as_ref(),
            wake.saturating_duration_since(Instant::now()),
        );
    };
    // A normal exit still stops what the child left behind, and the call returns only with the proof that nothing is left.
    if let Err(shortfall) = stop_everything(containment, &mut child) {
        lose(&scope, shortfall.clone());
        return Err(RunError::NotQuiescent {
            what: bound.what.clone(),
            shortfall,
        });
    }
    settle(containment, &scope);
    let out: Vec<u8> = finished(&stdout, &bound.what)?;
    let err: Vec<u8> = finished(&stderr, &bound.what)?;
    if let Some(receiver) = writer {
        match receiver.recv_timeout(READER_GRACE) {
            Ok(Ok(())) => {}
            Ok(Err(error)) if error.kind() == io::ErrorKind::BrokenPipe => {}
            Ok(Err(error)) => return Err(RunError::Io(error)),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                return Err(RunError::IncompleteInput {
                    what: bound.what.clone(),
                });
            }
        }
    }
    // What:     `start.the_verdict()` reads the scope's mark now that the launcher is gone: a byte is the command beginning, an empty
    //           channel is a start that never reached it, and anything else is a question this run cannot answer.
    // Why:      The marker writes its byte before the command's own image takes over, so nothing the command prints or writes can
    //           stand where that byte does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = start.theVerdict()
    // ```
    let began: crate::scope_start_mark::StartVerdict = start.the_verdict();
    return Ok(OneAttempt {
        output: Output {
            status,
            stdout: out,
            stderr: err,
        },
        start: began,
    });
}

/// The tests of the bounded child runs.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "bounded_run_tests.rs"]
mod bounded_run_tests;
