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
//! the sweep is asked within `SWEEP_CEILING` and left behind past it,
//! each line is written without waiting for room,
//! and the signal that began the stop is read from an atomic and raised.
//!  The last resort stays the last resort:
//! `LAST_RESORT` (`stop_of_the_service_noticed_by_its_children.rs`) is the settle bound and one more grace,
//! and the work after the line fits inside that grace,
//! so a shutdown whose worker is blocked anywhere still ends,
//! and the control `wait_ceilings_tests.rs` holds that sum.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const sweep = startTheSweepAtTheStop(); const settled = await tellTheStopAndWait(SETTLE_CEILING);
//! if (settled === 'at the bound') sayTheStopLine(); if (sweep.ask(SWEEP_CEILING) !== 'completely') sayWhichRemovalWasLeft();
//! process.kill(process.pid, stopSignal);
//! ```

use crate::journald_native::send_without_waiting;
use crate::service_runtime_build_report::{
    EXIT_NO_WORKER,
    no_worker_words,
    start_what_the_service_cannot_serve_without,
};
use crate::service_sweep_of_the_markers_at_the_stop::{
    Swept,
    TheSweepOfMarkersAtTheStop,
    start_the_sweep_at_the_stop,
};
use crate::service_timing::LOG_PREFIX;
use crate::stop_of_the_service_noticed_by_its_children::{
    SETTLE_CEILING,
    Settled,
    end_by_the_signal,
    is_noticing,
    stopping_signal,
    tell_the_stop,
    unfinished_work,
    wait_for_the_work,
};
use crate::wait_ceilings::SWEEP_CEILING;
use std::time::{
    Duration,
    Instant,
};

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
        crate::service_error!("{}", no_worker_words("the shutdown after a stop"));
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
/// a step that waited in the kernel past the bound left the end of the service to the last-resort alarm
/// (the release gate of 2026-11-15,
/// `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
/// "Cause P").
///  The lines it writes never wait for room:
/// a service whose standard error is a full pipe must still end,
/// as the handler's line never waits either (`service_signal.rs`).
async fn shut_down_after_a_stop() {
    tell_the_stop().await;
    // The sweep's thread is started here, at the stop, and asked after the work in flight has settled
    //  (`service_sweep_of_the_markers_at_the_stop.rs`): a thread started where the sweep is asked for would put its own start
    //  inside the grace the last-resort alarm leaves.
    let sweep: TheSweepOfMarkersAtTheStop = start_the_sweep_at_the_stop();
    let settled: Settled = wait_for_the_work(SETTLE_CEILING).await;
    if settled == Settled::AtTheBound {
        let line: String = format!(
            "{LOG_PREFIX}stopped: {} pieces of work were still unfinished after {} seconds, so the service ends now and leaves \
             them; any commit this stop cut was not made, so run it again, and the next commit in this worktree keeps it on a \
             kept reference\n",
            unfinished_work(),
            SETTLE_CEILING.as_secs()
        );
        // A line that cannot be written without waiting is lost: the exit is what matters.
        let _written = send_without_waiting(libc::STDERR_FILENO, line.as_bytes());
    }
    // The marker made ahead for the next batch is the service's own, and `SPEC.md` "Removing the lock and what is made durable"
    // says it "is removed when the service ends, whichever way its loop ends". This shutdown ends the process by the signal, so
    // no destructor of the serve loop runs; the file the landing thread made is removed by the sweep asked here, once no landing
    // is in flight, and before the exit. A sweep that does not answer inside `SWEEP_CEILING` is left behind, and what it did not
    // reach is the next acquisition's to remove, as a killed service's markers already are.
    let began: Instant = Instant::now();
    match sweep.ask(SWEEP_CEILING) {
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
///  Says, in the service's log,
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
///  The line is written without waiting for room,
///  as the stop's own line is:
///  a step that waits for a stream here would be one more step after the line that the alarm has to end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sayWhichRemovalWasLeft(waited, why); writeWithoutWaiting(stderr, line)
/// ```
///
/// @param waited - how long the stop waited for the sweep
///
/// @param why - what kept the sweep from running at all, when a thread was refused
///
/// @example
/// ```ts
/// say_which_removal_was_left(began.elapsed(), undefined);
/// ```
fn say_which_removal_was_left(
    waited: Duration,
    why: Option<&str>,
) {
    let line: String = match why {
        Some(reason) => format!(
            "{LOG_PREFIX}stopped: the removal of the markers made ahead did not run, because {reason}, so the service ends now \
             and leaves them; the next command that takes this index removes them\n"
        ),
        None => format!(
            "{LOG_PREFIX}stopped: the removal of the markers made ahead was still unfinished after {} ms, so the service ends \
             now and leaves them; the next command that takes this index removes them\n",
            waited.as_millis()
        ),
    };
    // A line that cannot be written without waiting is lost: the raise of the signal is what matters.
    let _written = send_without_waiting(libc::STDERR_FILENO, line.as_bytes());
}
