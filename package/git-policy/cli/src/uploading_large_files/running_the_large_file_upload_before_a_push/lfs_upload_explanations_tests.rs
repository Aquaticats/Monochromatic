//! Controls for the sentences an upload's stop is explained in:
//!  a push whose connection to the remote is open and silent is ended at the connected window,
//! and the words of that ending name the window that fired rather than a setting that cannot move it.
//! Why:
//!  The words are this program's and the window is the library's clock,
//!  so the control stands beside the file that writes them,
//!  where it may name the library's clock and no library file names this program
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  "Tests that name a higher crate").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a program control: it drives the library's clock and reads the program's words
//! ```
#![cfg(unix)]

/// What:
///  The clock of a push's progress and the patience it keeps,
///  which are the library's.
/// Why:
///  A library file may name no program file,
///  and this file is the program's,
///  so the direction of the use is the one the plan allows.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::measuring_progress_of_a_program_and_what_it_started::{
    Clock,
    Patience,
};
/// What:
///  What ended a push and which window did it,
///  which the clock answers and the words describe.
/// Why:
///  The control reads the ending the clock gave and hands it to the words.
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_cause_and_words::StopCause;
/// What:
///  The one way a control starts a child that ends with the test thread.
/// Why:
///  A stand-in that outlived its control would hold the run's own output open.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
/// What:
///  `Child` is a started program this process owns,
///  `Command` is the request that starts one,
///  and `Stdio` says where its three streams stand.
/// Why:
///  The holder below is a shell started with its output discarded.
use std::process::{
    Child,
    Command,
    Stdio,
};
/// What:
///  `Duration` is a span of time and `Instant` is a moment of the monotonic clock.
/// Why:
///  The window is a duration and the control's bound is measured from one moment.
use std::time::{
    Duration,
    Instant,
};

/// Pause between two looks of a control,
/// shorter than every limit it uses.
const LOOK: Duration = Duration::from_millis(50);

/// End a child the control started,
/// and every process it started.
fn end(child: Child) {
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_ended_with_its_whole_group::end_with_its_group(child);
}

/// A push whose connection to the remote is open and silent is ended when the connected window passes (owner,
/// 2026-11-03:
/// "Bound it,
/// keep retrying"):
/// the clock stops it as a stall,
/// long after the stall window of a push with no connection,
/// and the service's retry plan keeps the push.
#[test]
fn a_silent_open_connection_is_ended_at_the_connected_window() {
    let listener: std::net::TcpListener =
        std::net::TcpListener::bind("127.0.0.1:0").expect("a listener");
    let port: u16 = listener.local_addr().expect("address").port();
    // The child holds an established connection to the listener and then does nothing: the remote that has not answered.
    let mut holder: Command = Command::new("bash");
    holder
        .args([
            "-c",
            format!("exec 3<>/dev/tcp/127.0.0.1/{port}; sleep 30").as_str(),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let child: Child = spawn_owned(&mut holder).expect("start the holder");
    let (_accepted, _) = listener.accept().expect("the holder connects");
    let stall: Duration = Duration::from_millis(1500);
    let window: Duration = Duration::from_millis(3500);
    let mut clock: Clock = Clock::start(
        child.id(),
        Patience::Progress {
            stall,
            connected: Duration::ZERO,
        },
    )
    .with_connected_window(window);
    let began: Instant = Instant::now();
    let cause: Option<StopCause> = loop {
        if let Some(cause) = clock.check() {
            break Some(cause);
        }
        if began.elapsed() > window * 4 {
            break None;
        }
        std::thread::sleep(LOOK);
    };
    end(child);
    let Some(StopCause::Stalled(report)) = cause else {
        panic!(
            "the silent connection was not ended within {:?}",
            began.elapsed()
        )
    };
    assert!(
        report.limit == window && began.elapsed() >= window,
        "ended at the connected window: {:?}; the clock answered the window {:?} with the limit {:?}, where this control \
         stated the connected window {window:?} and the stall window {stall:?}, so a stop this early is the limit the \
         clock held and not a window that truly passed",
        began.elapsed(),
        report.window,
        report.limit
    );
    // The words of the stop name the window that fired, and never offer the stall setting as its remedy: the setting does
    //  not change the connected window, so advice to set it sends its reader to a limit that cannot be moved.
    let words: String = crate::uploading_large_files::running_the_large_file_upload_before_a_push::lfs_upload_explanations::stopped_upload_words(
        &StopCause::Stalled(report),
        None,
    );
    assert!(
        !words.contains("to allow longer"),
        "a connected stop does not offer a setting that cannot change its window: {words}"
    );
    assert!(
        words.contains(&format!(
            "{} does not change this window",
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::how_long_a_push_may_show_nothing::PUSH_DEADLINE_VARIABLE
        )),
        "the setting is named as one that does not move this window: {words}"
    );
    assert!(
        words.contains("fixed at"),
        "the window it was ended by is named: {words}"
    );
    assert!(
        words.contains("git lfs push --all"),
        "a remedy that works is named: {words}"
    );
}
