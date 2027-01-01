//! What:
//!  The service's own shutdown:
//! a task of the runtime that waits for the stop handler's wake,
//! tells every waiter that the stop came,
//! starts the thread that removes the markers made ahead,
//! waits a bounded time for the Git processes and the landing in flight to end,
//! asks that thread for its sweep within a bound of its own,
//! and ends the process by the signal that stopped it.
//! Why:
//!  The owner's pick for open choice 12 (2026-11-07T22:19:43-05:00,
//! verbatim "C:
//! shutdown stops its Gits (Recommended)"):
//! the handler only records the stop (`service_signal.rs`),
//! and this task,
//! which is the service's own code and not a handler,
//! is what stops the Gits,
//! with a bound on every wait.
//! Each waiter ends the one child it owns when it is told (`stop_of_the_service_noticed_by_its_children.rs`),
//! so there is no table of children and no lock.
//!  Every step after the line that says the service ends now has a bound of its own or a shape that cannot wait:
//! a line is written on a thread of its own and waited for no longer than `WARNING_WRITE_CEILING`
//! (a descriptor that is a file can wait in the kernel where a socket is sent to without waiting),
//! the sweep is asked within `SWEEP_CEILING` and left behind past it,
//! and the signal that began the stop is read from an atomic and raised.
//!  The alarm stays the last resort:
//! `LAST_RESORT` (`stop_of_the_service_noticed_by_its_children.rs`) is the settle bound and one more grace,
//! and the work after the line fits inside that grace,
//! so a shutdown whose worker is blocked anywhere still ends,
//! and `wait_ceilings_tests.rs` holds that sum.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sweep = startTheSweepAtTheStop(); const settled = await tellTheStopAndWait(SETTLE_CEILING);
//! if (settled === 'at the bound') sayWithinOneWrite(theStopLine()); if (await sweep.ask(SWEEP_CEILING) !== 'completely') sayWithinOneWrite(whichRemovalWasLeft());
//! process.kill(process.pid, stopSignal);
//! ```

use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
    SETTLE_CEILING,
    Settled,
    end_by_the_signal,
    is_noticing,
    stopping_signal,
    tell_the_stop,
    unfinished_work,
    wait_for_the_work,
};
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_stream_writer::send_without_waiting;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_runtime_build_report::{
    EXIT_NO_WORKER,
    no_worker_words,
    start_what_the_service_cannot_serve_without,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_sweep_of_the_markers_at_the_stop::{
    Swept,
    TheSweepOfMarkersAtTheStop,
    start_the_sweep_at_the_stop,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::stamped_line;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    SWEEP_CEILING,
    WARNING_WRITE_CEILING,
};
use std::time::{
    Duration,
    Instant,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::error;

/// What:
///  Starts the shutdown task on the process's runtime,
/// waiting `RUNTIME_BUILD_PATIENCE` for a build that missed its deadline,
/// or ends the service with a plain line and status 4 when no worker arrived.
/// Why:
///  A service that cannot shut down in order would end a stop by the last-resort alarm only,
/// and the acceptor needs the same worker,
/// so a service without one cannot serve at all;
/// a build that merely outlasted `BUILD_DEADLINE` is waited for rather than given up on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startOrExit('the shutdown after a stop', () => shutDownAfterAStop());
/// ```
pub(crate) fn start_shutdown_after_a_stop_or_exit() {
    // A process that never prepared to notice a stop (a development run, or a control that serves on a thread of its own) has no
    //  handler to wake a shutdown, and a shutdown with nothing to wait for must not end it.
    if !is_noticing() {
        return;
    }
    if start_what_the_service_cannot_serve_without(
        "the shutdown after a stop",
        shut_down_after_a_stop(),
    )
    .is_none()
    {
        error(format!("{}", no_worker_words("the shutdown after a stop")).as_str());
        std::process::exit(EXIT_NO_WORKER);
    }
}

/// What:
///  Waits for a stop,
///  tells it,
///  starts the thread of the removal the stop ends with,
///  waits for the work in flight within the bound,
///  asks that thread for its removal within its own bound,
///  and ends the process by the signal.
/// Why:
///  This is the order a person's stop takes through the service,
/// and each step after the line that says it ends now is bounded or cannot wait:
/// a step that waited in the kernel or on another thread past the bound left the end of the service to the last-resort
/// alarm (the release gate of 2026-11-15,
/// two controls of `binary_service_stop_ends_its_gits` read signal 14 where they expect 15;
/// `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
/// "Cause R").
///  A line it writes never holds the end of the service either:
/// it goes to a thread of its own and is waited for no longer than `WARNING_WRITE_CEILING`,
/// and a line that cannot be written in that time is lost,
/// as the handler's line is lost when its stream is full (`service_signal.rs`).
async fn shut_down_after_a_stop() {
    tell_the_stop().await;
    // The sweep's thread is started here, at the stop, and asked after the work in flight has settled
    //  (`service_sweep_of_the_markers_at_the_stop.rs`): a thread started where the sweep is asked for would put its own start
    //  inside the grace the last-resort alarm leaves.
    let mut sweep: TheSweepOfMarkersAtTheStop = start_the_sweep_at_the_stop();
    let settled: Settled = wait_for_the_work(SETTLE_CEILING).await;
    if settled == Settled::AtTheBound {
        let line: String = stamped_line(
            format!(
                "stopped: {} pieces of work were still unfinished after {} seconds, so the service ends now and leaves them; \
                 any commit this stop cut was not made, so run it again, and the next commit in this worktree keeps it on a \
                 kept reference",
                unfinished_work(),
                SETTLE_CEILING.as_secs()
            )
            .as_str(),
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::wall_millis(),
        );
        say_the_line(line);
    }
    // The marker made ahead for the next batch is the service's own, and `SPEC.md` "Removing the lock and what is made durable"
    // says it "is removed when the service ends, whichever way its loop ends". This shutdown ends the process by the signal, so
    // no destructor of the serve loop runs; the file the landing thread made is removed by the sweep asked here, once no landing
    // is in flight, and before the exit. A sweep that does not answer inside `SWEEP_CEILING` is left behind, and what it did not
    // reach is the next acquisition's to remove, as a killed service's markers already are.
    let began: Instant = Instant::now();
    match sweep.ask(SWEEP_CEILING).await {
        Swept::Completely => {}
        Swept::AtTheBound => say_which_removal_was_left(began.elapsed(), None),
        Swept::NoThread => {
            say_which_removal_was_left(Duration::ZERO, Some("no thread could be started for it"))
        }
    }
    // A wake without a recorded signal cannot happen (the handler records first); nothing is ended for it.
    let Some(signal) = stopping_signal() else {
        return;
    };
    end_by_the_signal(signal);
}

/// What:
///  Writes one line of the shutdown's own to standard error,
///  on a thread of its own,
///  and waits for it no longer than `WARNING_WRITE_CEILING`.
/// Why:
///   A descriptor that is a socket is sent to without waiting,
///  but the same line goes to whatever a test or a redirection put on standard error,
///  and a write to a file can wait in the kernel through a filesystem's own writeback:
///  on 2026-11-30 a stop at the gate's two-GiB cap wrote its line and was ended by the alarm 3.7 s later,
///  with the raise that follows it never run
///  (`doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
///  "Cause R").
///  A line is not worth that wait:
/// the thread is left behind at the ceiling,
///  the line is lost,
///  and the service ends by the signal it was stopped with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// workWithin(WARNING_WRITE_CEILING, () => sendWithoutWaiting(2, line));
/// ```
///
/// @param line - the whole line,
/// with its prefix,
/// its time and its newline
///
/// @example
/// ```ts
/// say_the_line(stamped_line("stopped: …", wall_millis()));
/// ```
fn say_the_line(line: String) {
    let bytes: Vec<u8> = line.into_bytes();
    let _written: Option<Result<usize, libc::c_int>> =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::work_awaited_within_a_ceiling::work_within(
            WARNING_WRITE_CEILING,
            move || {
                return send_without_waiting(libc::STDERR_FILENO, bytes.as_slice());
            },
        );
}

/// What:
///  Says,
///  in the service's log,
///  that the removal of the markers made ahead did not finish,
///  which wait it was,
///  how long it waited,
///  that the service ends now,
///  and who removes what it did not reach.
/// Why:
///   A stop that gives up the sweep leaves markers in the person's Git directory,
///  and a person or a later reader of the journal must find why they are there without a stack or a guess;
///  the sweep is the only wait of this shutdown that can be given up,
///  so the line names it and its duration rather than saying that something was left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// say_the_line(stamped_line(whichRemovalWasLeft(waited, why), wall_millis()))
/// ```
///
/// @param waited - how long the stop waited for the sweep
///
/// @param why - what kept the sweep from running at all,
/// when a thread was refused
///
/// @example
/// ```ts
/// say_which_removal_was_left(began.elapsed(), undefined);
/// ```
fn say_which_removal_was_left(
    waited: Duration,
    why: Option<&str>,
) {
    let words: String = match why {
        Some(reason) => format!(
            "stopped: the removal of the markers made ahead did not run, because {reason}, so the service ends now and leaves \
             them; the next command that takes this index removes them"
        ),
        None => format!(
            "stopped: the removal of the markers made ahead was still unfinished after {} ms, so the service ends now and \
             leaves them; the next command that takes this index removes them",
            waited.as_millis()
        ),
    };
    say_the_line(stamped_line(
        words.as_str(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_line_text::wall_millis(),
    ));
}
