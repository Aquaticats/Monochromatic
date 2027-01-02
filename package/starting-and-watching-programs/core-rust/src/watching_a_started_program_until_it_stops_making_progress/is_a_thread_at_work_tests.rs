//! Controls for the signs of a thread:
//! a thread that sleeps is judged quiet after the window,
//! a thread that keeps writing is never judged quiet,
//! and a measured job leaves its longest gap in the ledger.
#![cfg(target_os = "linux")]

use super::*;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;
use std::sync::mpsc::channel;

/// A window past the sampling interval,
/// so a thread that works shows its work at a sample before the window runs out;
/// twenty times the pause between two writes of the writer control,
/// so a busy machine's delay
/// does not read as a quiet window.
const WINDOW: Duration = Duration::from_secs(4);

/// How long a control waits for a verdict before it fails:
/// the hang limit every test of this crate waits under.
const PATIENCE: Duration = monochromatic_waiting_in_tests::A_HANG;

/// The thread's own number is a number the kernel knows.
#[test]
fn the_calling_thread_has_a_number() {
    let tid: i32 = current_thread_id().expect("Linux names threads");
    assert!(std::path::Path::new(format!("/proc/self/task/{tid}").as_str()).exists());
}

/// A thread that sleeps is judged quiet once the window has passed,
/// and its quiet gap is at least the window.
#[test]
fn a_sleeping_thread_is_judged_quiet_after_the_window() {
    let (sender, receiver) = channel::<i32>();
    let (release, released) = channel::<()>();
    let sleeper = std::thread::spawn(move || {
        sender
            .send(current_thread_id().expect("a thread number"))
            .expect("tell the control");
        // The sleeper stays alive until the control has its verdict, so a starved host cannot
        // let the thread end before the verdict is read.
        let _let_go = released.recv();
    });
    let tid: i32 = receiver.recv().expect("the sleeper's number");
    let mut clock: ThreadClock = ThreadClock::start(tid, WINDOW, false);
    let began: Instant = Instant::now();
    while !clock.quiet() {
        assert!(
            began.elapsed() < PATIENCE,
            "a sleeping thread was never judged quiet"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        clock.longest_quiet() >= WINDOW,
        "{:?}",
        clock.longest_quiet()
    );
    release.send(()).expect("let the sleeper end");
    sleeper.join().expect("the sleeper ends");
}

/// A thread that keeps writing a file is never judged quiet however long it runs,
/// and its gap stays under the window.
#[test]
fn a_writing_thread_is_never_judged_quiet() {
    let root: PathBuf = fixture("thread-quiet-writer");
    let target: PathBuf = root.join("progress");
    let (sender, receiver) = channel::<i32>();
    let rounds: u32 = 20;
    let writer = std::thread::spawn(move || {
        sender
            .send(current_thread_id().expect("a thread number"))
            .expect("tell the control");
        for round in 0..rounds {
            std::fs::write(&target, round.to_string()).expect("write");
            std::thread::sleep(Duration::from_millis(200));
        }
    });
    let tid: i32 = receiver.recv().expect("the writer's number");
    let mut clock: ThreadClock = ThreadClock::start(tid, WINDOW, false);
    let mut judged_quiet: bool = false;
    while !writer.is_finished() {
        judged_quiet |= clock.quiet();
        std::thread::sleep(Duration::from_millis(20));
    }
    let longest: Duration = clock.longest_quiet();
    writer.join().expect("the writer ends");
    assert!(!judged_quiet, "a thread that kept writing was judged quiet");
    assert!(longest < WINDOW, "{longest:?}");
    remove(root.as_path());
}

/// A thread that cannot be read is never judged quiet:
/// nothing was measured,
/// so nothing is known.
#[test]
fn an_unreadable_thread_is_never_judged_quiet() {
    let mut clock: ThreadClock = ThreadClock::start(i32::MAX, Duration::ZERO, false);
    std::thread::sleep(Duration::from_millis(5));
    assert!(!clock.quiet());
}

/// A measured job runs to its end and leaves the gap of its sleep in the ledger,
/// under the step's name.
#[test]
fn a_measured_job_leaves_its_gap_in_the_ledger() {
    crate::watching_a_started_program_until_it_stops_making_progress::longest_quiet_gaps::drain();
    let pause: Duration = Duration::from_millis(900);
    let whole_started: Instant = Instant::now();
    let measurement: QuietMeasurement = QuietMeasurement::begin("measured fixture");
    std::thread::sleep(pause);
    measurement.finish();
    let whole: Duration = whole_started.elapsed();
    let figures =
        crate::watching_a_started_program_until_it_stops_making_progress::longest_quiet_gaps::drain(
        );
    let kept = figures
        .iter()
        .find(|(step, _)| {
            return step == "measured fixture";
        })
        .expect("the step is in the ledger");
    assert!(
        kept.1 >= pause / 2 && kept.1 <= whole,
        "{kept:?} in a whole of {whole:?}"
    );
}
