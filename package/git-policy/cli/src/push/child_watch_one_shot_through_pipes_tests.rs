//! Controls for the one-shot watched run that ends at a ceiling (`StepBound::EndAt`):
//! its output is read through pipes on the
//!  runtime and comes back whole,
//! a call from inside the runtime is refused before a child starts,
//! no descriptor stays open
//!  after a run,
//! and the run no longer waits for the child with a blocking call of the standard library.
#![cfg(unix)]

use super::*;
use crate::process::output_capture::STEP_OUTPUT_LIMIT;
use crate::push::child_watch_clock_marks_and_stopping::WatchTerms;
use crate::push::child_watch_one_shot_run::output_watched;
use crate::push::child_watch_step_bounds_and_errors::StepBound;
use std::process::{
    Command,
    Output,
    Stdio,
};

/// More bytes than the captured steps keep (`STEP_OUTPUT_LIMIT` is the tail they keep),
/// so a run that kept only a tail would show.
const BEYOND_THE_KEPT_TAIL: usize = STEP_OUTPUT_LIMIT + STEP_OUTPUT_LIMIT / 4;

/// The quiet window a control states:
/// far longer than any run here takes,
/// so no run below is ended by it.
const A_LONG_WINDOW: Duration = Duration::from_secs(3600);

/// The ceiling a control states:
/// longer than every run here,
/// so a run that ends by itself is never cut by it.
const A_CEILING: Duration = Duration::from_secs(60);

/// The name of the variable that would change the window,
/// which the control states rather than reading the program's own.
const THE_WINDOW_VARIABLE: &str = "MONOCHROMATIC_TEST_CHILD_WAIT_SECONDS";

/// Terms a control states:
/// a window and a connected window far longer than any run here,
/// no notice kept anywhere,
/// because the watcher's terms are the caller's and this file names no part of the program.
fn long_window_terms() -> WatchTerms {
    return WatchTerms {
        limit: A_LONG_WINDOW,
        cadence: crate::push::wait_progress::Cadence {
            grace: Duration::from_millis(60),
            interval: Duration::from_millis(60),
        },
        notices: Box::new(std::io::sink()),
        on_a_landing: false,
        connected_window: A_LONG_WINDOW,
        window_variable: THE_WINDOW_VARIABLE,
        message_prefix: "monochromatic-git-policy-cli",
    };
}

/// A shell command line as a command with no input.
fn shell(line: &str) -> Command {
    let mut command: Command = Command::new("/bin/sh");
    command.arg("-c").arg(line).stdin(Stdio::null());
    return command;
}

/// How many descriptors this process holds.
fn open_descriptors() -> usize {
    return std::fs::read_dir("/proc/self/fd")
        .expect("the descriptor table")
        .count();
}

/// A step that writes more than the kept tail on both streams returns every byte of both,
/// in order:
/// the one-shot run that ends at
///  a ceiling returns all the output,
/// as `Command::output` does,
/// and not the tail the captured files keep.
#[test]
fn a_step_that_writes_far_more_than_the_kept_tail_returns_every_byte_of_both_streams() {
    let line: String = format!(
        "head -c {BEYOND_THE_KEPT_TAIL} /dev/zero | tr '\\0' a; head -c {BEYOND_THE_KEPT_TAIL} /dev/zero | tr '\\0' b >&2; exit 3"
    );
    let output: Output = output_watched(
        &mut shell(line.as_str()),
        "a loud step",
        long_window_terms(),
        StepBound::EndAt(A_CEILING),
    )
    .expect("the step ran to its end");
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(output.stdout.len(), BEYOND_THE_KEPT_TAIL);
    assert_eq!(output.stderr.len(), BEYOND_THE_KEPT_TAIL);
    assert!(
        output.stdout.iter().all(|byte| {
            return *byte == b'a';
        }),
        "standard output holds only what the step wrote to it"
    );
    assert!(
        output.stderr.iter().all(|byte| {
            return *byte == b'b';
        }),
        "standard error holds only what the step wrote to it"
    );
}

/// A call from inside the runtime is refused with an error before any child starts,
/// where waiting for the runtime from within it
///  would never end:
/// the marker the step would create is not there.
#[test]
fn a_call_from_inside_the_runtime_is_refused_and_starts_no_child() {
    let root: std::path::PathBuf =
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture("child-watch-refused-inside-the-runtime");
    let marker: std::path::PathBuf = root.join("started");
    let line: String = format!("touch '{}'", marker.display());
    let inner: std::io::Result<Output> = crate::foundation::lazy_runtime::run_on_runtime(async {
        return output_watched(
            &mut shell(line.as_str()),
            "a step started from inside the runtime",
            long_window_terms(),
            StepBound::EndAt(A_CEILING),
        );
    })
    .expect("the runtime");
    let started: bool = marker.exists();
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
    assert!(
        inner.is_err(),
        "a call from inside the runtime must be refused"
    );
    assert!(!started, "a refused call must not have started the step");
}

/// A run,
/// finished or ended at its bound,
/// leaves the descriptors of this process as it found them:
/// a write end of a pipe kept
///  open here would keep the reader from ever seeing the end of the output.
///  The table `/proc/self/fd` lists is every thread's,
/// so this control's body runs in a child of its own
///  (`crate::testing::process_wide_state_child_test_support`),
/// where no other control's thread opens or closes a descriptor beside the count
/// (issue 6511).
#[test]
fn a_run_leaves_no_descriptor_open() {
    crate::testing::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_run_leaves_no_descriptor_open",
        || {
            // The first run builds the runtime and its reactor, whose own descriptors stay for the life of the process.
            output_watched(
                &mut shell("exit 0"),
                "the warm-up",
                long_window_terms(),
                StepBound::EndAt(A_CEILING),
            )
            .expect("the warm-up ran");
            let before: usize = open_descriptors();
            for _ in 0..3 {
                output_watched(
                    &mut shell("printf out; printf err >&2"),
                    "a run to its end",
                    long_window_terms(),
                    StepBound::EndAt(A_CEILING),
                )
                .expect("the run");
            }
            let terms: WatchTerms = WatchTerms {
                limit: Duration::from_millis(300),
                cadence: crate::push::wait_progress::Cadence {
                    grace: Duration::from_millis(60),
                    interval: Duration::from_millis(60),
                },
                notices: Box::new(std::io::sink()),
                on_a_landing: false,
                connected_window: A_LONG_WINDOW,
                window_variable: THE_WINDOW_VARIABLE,
                message_prefix: "monochromatic-git-policy-cli",
            };
            output_watched(
                &mut shell("sleep 30"),
                "a run ended at its window",
                terms,
                StepBound::EndAt(A_CEILING),
            )
            .expect_err("a silent step is ended");
            assert_eq!(open_descriptors(), before);
        },
    );
}

/// The one-shot run that ends at a ceiling does not wait for its child with `wait_with_output` or any other blocking call of the
///  standard library:
/// the wait is the runtime's.
#[test]
fn the_one_shot_run_that_ends_at_a_ceiling_no_longer_blocks_a_thread_on_the_child() {
    let source: &str = include_str!("child_watch.rs");
    let code: String = source
        .lines()
        .filter(|line| {
            return !line.trim_start().starts_with("//");
        })
        .collect::<Vec<&str>>()
        .join("\n");
    assert!(
        !code.contains("wait_with_output"),
        "the run still waits for its child with `wait_with_output`"
    );
}

/// What:
///  The one-shot run ends a child the caller abandoned before it was published,
///  and the word it compares against is the word that caller gave it.
/// Why:
///   The owner may abandon a run before its child exists,
///  and the runner then ends the child the moment it publishes it
///  (`worktree_clone_conversion_size_read.rs`,
///  `abandon`),
///  so the cell holds one value that is no process id and the runner reads it.
///  That word is the program's,
///  and a run that held a word of its own would end a child on a marker only it knows:
///  a second caller's word must leave a child running,
///  and it does,
///  so the value the caller handed over is the one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const cell = 7; const out = await run(..., { cell, abandoned: 7 }); expect(out.signal).toBe('SIGKILL');
/// // const cell = 7; const out = await run(..., { cell, abandoned: -1 }); expect(out.code).toBe(0);
/// ```
#[cfg(unix)]
#[test]
fn the_run_ends_a_child_the_caller_abandoned_with_the_word_that_caller_gave_it() {
    use crate::push::child_watch_one_shot_run::TheChildACallerWatches;
    use std::os::unix::process::ExitStatusExt;
    use std::sync::Arc;
    use std::sync::atomic::AtomicI32;
    /// The word one control states as its own,
    /// which is no number a process has.
    const THE_CALLERS_WORD: i32 = 7;
    let abandoned_cell: Arc<AtomicI32> = Arc::new(AtomicI32::new(THE_CALLERS_WORD));
    let abandoned: Output =
        crate::push::child_watch_one_shot_run::output_watched_within_for_a_stop(
            &mut shell("sleep 0.2; exit 0"),
            "an abandoned step",
            "an abandoned step",
            long_window_terms(),
            true,
            StepBound::EndAt(A_CEILING),
            false,
            None,
            Some(TheChildACallerWatches {
                cell: &abandoned_cell,
                abandoned: THE_CALLERS_WORD,
            }),
        )
        .expect("the step was ended and its output read");
    assert_eq!(
        abandoned.status.signal(),
        Some(libc::SIGKILL),
        "the cell held the word this control stated, so the child was ended the moment it was published"
    );
    // The same cell and a word it does not hold, so the step runs its whole length.
    let kept_cell: Arc<AtomicI32> = Arc::new(AtomicI32::new(THE_CALLERS_WORD));
    let ran: Output = crate::push::child_watch_one_shot_run::output_watched_within_for_a_stop(
        &mut shell("sleep 0.2; exit 0"),
        "a kept step",
        "a kept step",
        long_window_terms(),
        true,
        StepBound::EndAt(A_CEILING),
        false,
        None,
        Some(TheChildACallerWatches {
            cell: &kept_cell,
            abandoned: THE_CALLERS_WORD + 1,
        }),
    )
    .expect("the step ran to its end");
    assert_eq!(
        ran.status.code(),
        Some(0),
        "the cell held no word this control stated, so the child ran its whole length"
    );
}
