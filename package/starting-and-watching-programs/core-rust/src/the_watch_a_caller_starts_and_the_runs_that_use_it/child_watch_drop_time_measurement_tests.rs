//! A measurement for the handover,
//! not a control:
//! how long dropping a watch takes (the watcher task ends and,
//! after a stop,
//! sweeps the lock files of the stopped step).
//! `WATCHER_END_BOUND` cites its result.
//!  The sweep's own half of this measurement stands beside the sweep,
//!  in `lock/stopped_git_locks_tests.rs` (`measure_how_long_a_lock_sweep_takes`),
//!  because the sweep is the program's and this file is the library's.
//!  Run:
//! `pants --no-pantsd export-codegen //package/git-policy/cli:native.test.host -- --run-ignored only --no-capture measure_how_long_dropping_a_watch`.
#![cfg(unix)]

use super::*;
/// What:
///  `wait_within` collects a child this measurement owns,
///  ending it at the ceiling it is given
///  (siblings a reader might expect:
///  `Child::wait`,
///  which waits for ever;
///  `try_wait`,
///  which only looks).
/// Why:
///  The measurement kills its own child and then reaps it,
///  so the reap takes a bound of the crate's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitWithin } from '../process/child-waited-for-within-a-ceiling.ts'
/// ```
use crate::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
/// What:
///  `STOP_GRACE` is the crate's own bound on how long a stop waits after the kill for a member the kernel holds
///  (sibling a reader might expect:
///  `CHILD_TEST_DEADLINE`,
///  which bounds a child that is expected to work).
/// Why:
///  The reap below follows this measurement's own `kill`,
///  which is the one state that constant's doc sizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { STOP_GRACE } from './child-watch-clock-marks-and-stopping.ts'
/// ```
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
use crate::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::StepBound;
use std::process::{
    Command,
    Stdio,
};

/// The longest time a stopped step took past its window until the call returned,
/// in microseconds,
/// in any run of the measurements below on 2026-11-07 (a child that answers the stop request at once;
/// the signal,
/// the 10 ms look,
/// the lock sweep and the drop).
const LONGEST_STOP_TAIL_SEEN_MICROS: u64 = 41_680;

/// How many times that tail the end bound adds beyond the stop's grace:
/// a stop that must wait out the grace still has to be followed by a kill,
/// a sweep and the drop.
const STOP_TAIL_MARGIN: u32 = 20;

/// The longest delay seen of a check and a rename,
/// in microseconds,
/// on which the owner's margin below is applied to a stop
///  (`foundation/private_storage_hold_time_measurement_tests.rs`,
/// `LONGEST_HOLD_SEEN_MICROS`).
const LONGEST_DELAY_SEEN_MICROS: u64 = 6_031_986;

/// The owner's pick,
/// 2026-11-07,
/// "3x worst case",
/// for how long a stop waits for a Git that cannot be interrupted before it forces the end.
const OWNER_MARGIN: u32 = 3;

/// Dropping a watch may wait for the watcher task for as long as a stop can legitimately last:
/// the longest a stop waits for a member
///  that cannot be interrupted (the owner's multiple of the longest delay seen),
/// then the longest tail measured with its margin.
///  A bound below that would cancel the kill of a stubborn descendant that holds no pipe.
#[test]
fn the_end_bound_covers_a_stop_at_its_longest_and_the_longest_tail_measured() {
    let longest_stop: Duration = Duration::from_micros(LONGEST_DELAY_SEEN_MICROS) * OWNER_MARGIN;
    let covered: Duration =
        longest_stop + Duration::from_micros(LONGEST_STOP_TAIL_SEEN_MICROS) * STOP_TAIL_MARGIN;
    assert!(
        WATCHER_END_BOUND >= covered,
        "{WATCHER_END_BOUND:?} does not cover {covered:?}"
    );
}

/// How many drops of each kind are timed.
const DROPS: usize = 300;

/// How many stops are timed (each takes a notice,
/// a signal and the grace of a child that answers it).
const STOPS: usize = 20;

/// Prints the spread of `micros`:
/// how many,
/// the middle,
/// the 99th and 99.9th percentile and the largest,
/// in microseconds.
fn print_spread(
    label: &str,
    mut micros: Vec<u128>,
) {
    micros.sort_unstable();
    let at = |per_thousand: usize| -> u128 {
        return micros[(micros.len() * per_thousand / 1000).min(micros.len() - 1)];
    };
    println!(
        "{label}: n={} median={}us p99={}us p99.9={}us max={}us",
        micros.len(),
        at(500),
        at(990),
        at(999),
        micros.last().copied().unwrap_or(0)
    );
}

/// The ceiling a control states:
/// longer than every stop here,
/// so a stop is ended by its own window and never by this bound.
const A_CEILING: Duration = Duration::from_secs(60);

/// The connected window a control states:
/// longer than any stop here,
/// so no stop is read as a stall of a silent connection.
const A_CONNECTED_WINDOW: Duration = Duration::from_secs(3600);

/// The name of the variable that would change the window,
/// which the control states rather than reading the program's own.
const THE_WINDOW_VARIABLE: &str = "MONOCHROMATIC_TEST_CHILD_WAIT_SECONDS";

/// Terms with a long window and a quick cadence,
/// which are the control's own,
/// because the watcher's terms are its caller's and this file names no part of the program.
fn terms(limit: Duration) -> WatchTerms {
    return WatchTerms {
        limit,
        cadence: crate::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence {
            grace: Duration::from_millis(60),
            interval: Duration::from_millis(60),
        },
        notices: Box::new(std::io::sink()),
        on_a_landing: false,
        connected_window: A_CONNECTED_WINDOW,
        window_variable: THE_WINDOW_VARIABLE,
        message_prefix: "monochromatic-git-policy-cli",
    };
}

/// Times the drop of a watch between waits,
/// in the middle of a wait,
/// and the whole of a stop;
/// and the sweep alone in a repository.
#[test]
#[ignore = "a measurement for the handover, not a control"]
fn measure_how_long_dropping_a_watch_takes() {
    let mut child: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        Command::new("sleep").arg("120").stdin(Stdio::null()),
    )
    .expect("a child to name");
    let mut idle: Vec<u128> = Vec::new();
    let mut in_a_wait: Vec<u128> = Vec::new();
    for _ in 0..DROPS {
        let idle_watch: ChildWatch = ChildWatch::start(
            "an idle watch",
            child.id(),
            terms(Duration::from_secs(3600)),
        );
        // The task is started on a worker; let it reach its first wait for a mark.
        std::thread::sleep(Duration::from_millis(2));
        let idle_started: Instant = Instant::now();
        drop(idle_watch);
        idle.push(idle_started.elapsed().as_micros());
        let waiting_watch: ChildWatch = ChildWatch::start(
            "a watch in a wait",
            child.id(),
            terms(Duration::from_secs(3600)),
        );
        waiting_watch.begin();
        std::thread::sleep(Duration::from_millis(80));
        let waiting_started: Instant = Instant::now();
        drop(waiting_watch);
        in_a_wait.push(waiting_started.elapsed().as_micros());
    }
    child.kill().expect("end the child");
    // What: `wait_within(child, STOP_GRACE)` collects the child this measurement killed, under the crate's stop grace.
    // Why:  a child the kernel will not release must not hold the measurement; the answer is let go because the
    //  measurement judges only the drop times above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reaped = waitWithin(child, STOP_GRACE);
    // ```
    let _reaped = wait_within(child, STOP_GRACE);
    print_spread("drop between waits", idle);
    print_spread(
        "drop in the middle of a wait (a notice may be out)",
        in_a_wait,
    );
    let window: Duration = Duration::from_millis(300);
    let mut overshoot: Vec<u128> = Vec::new();
    for _ in 0..STOPS {
        let started: Instant = Instant::now();
        output_watched(
            Command::new("sleep").arg("120").stdin(Stdio::null()),
            "a silent step",
            terms(window),
            StepBound::EndAt(A_CEILING),
            None,
        )
        .expect_err("ended");
        overshoot.push(started.elapsed().saturating_sub(window).as_micros());
    }
    print_spread(
        "a stopped step: time past its window until the call returns (signal, grace, lock sweep, drop)",
        overshoot,
    );
}
