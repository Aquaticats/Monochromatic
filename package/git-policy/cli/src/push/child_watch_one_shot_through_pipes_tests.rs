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
use crate::push::child_class::ChildClass;
use crate::push::child_watch_clock_marks_and_stopping::WatchTerms;
use crate::push::child_watch_one_shot_run::output_watched;
use crate::push::child_watch_step_bounds_and_errors::StepBound;
use crate::service::wait_ceilings::OBJECT_STEP_CEILING;
use std::process::{
    Command,
    Output,
    Stdio,
};

/// More bytes than the captured steps keep (`STEP_OUTPUT_LIMIT` is the tail they keep),
/// so a run that kept only a tail would show.
const BEYOND_THE_KEPT_TAIL: usize = STEP_OUTPUT_LIMIT + STEP_OUTPUT_LIMIT / 4;

/// Terms of the Git-question class:
/// its window is far longer than any control here runs.
fn long_window_terms() -> WatchTerms {
    return crate::transaction::transaction_git::watch_terms_of(ChildClass::Object, false);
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
        StepBound::EndAt(OBJECT_STEP_CEILING),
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
        crate::testing::disposable_test_folders::fixture("child-watch-refused-inside-the-runtime");
    let marker: std::path::PathBuf = root.join("started");
    let line: String = format!("touch '{}'", marker.display());
    let inner: std::io::Result<Output> = crate::foundation::lazy_runtime::run_on_runtime(async {
        return output_watched(
            &mut shell(line.as_str()),
            "a step started from inside the runtime",
            long_window_terms(),
            StepBound::EndAt(OBJECT_STEP_CEILING),
        );
    })
    .expect("the runtime");
    let started: bool = marker.exists();
    crate::testing::disposable_test_folders::remove(root.as_path());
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
                StepBound::EndAt(OBJECT_STEP_CEILING),
            )
            .expect("the warm-up ran");
            let before: usize = open_descriptors();
            for _ in 0..3 {
                output_watched(
                    &mut shell("printf out; printf err >&2"),
                    "a run to its end",
                    long_window_terms(),
                    StepBound::EndAt(OBJECT_STEP_CEILING),
                )
                .expect("the run");
            }
            let sink: crate::testing::test_support::fixture_notice_sinks::SharedSink =
                crate::testing::test_support::fixture_notice_sinks::SharedSink::default();
            let terms: WatchTerms = WatchTerms {
                limit: Duration::from_millis(300),
                cadence: crate::push::wait_progress::Cadence {
                    grace: Duration::from_millis(60),
                    interval: Duration::from_millis(60),
                },
                notices: Box::new(sink),
                on_a_landing: false,
                connected_window: crate::service::wait_ceilings::CONNECTED_PUSH_QUIET_WINDOW,
                window_variable: crate::push::child_class::CHILD_WAIT_VARIABLE,
                message_prefix: "monochromatic-git-policy-cli",
            };
            output_watched(
                &mut shell("sleep 30"),
                "a run ended at its window",
                terms,
                StepBound::EndAt(OBJECT_STEP_CEILING),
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
///  `no_library_file_names_the_lock_records_of_a_child` fails on a code line of either watched-run file that names
///  `lock_holder_records`, the program's record of the children this process started.
/// Why:
///  The plan lifts the files the placement data puts in `starting-and-watching-programs` into a library that must
///  stand alone, and the split's check refuses a library file that names a program file
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  section "The crate split").
///  The watched run starts the child and takes the note of that child from its caller as a value, so these two files
///  name no program file and the library can stand.
/// Scope:
///  the two files this library's watched runs stand in, each named here and read with `include_str!`:
///  `child_watch_one_shot_run.rs` and `child_watch_output_watched_on_the_runtime.rs`.
///  What it cannot see: a third release file the placement data puts in this library that names the same module,
///  because this control reads two files by name rather than the data, and the data's keys keep the level
///  `native/` the tree no longer has; and a line whose first characters are `//` is no code line, so the module a
///  comment names is no finding.
/// Anchor:
///  each file's text must hold `child.id()`, the number every note of a started child is given,
///  so a file that moved or emptied stops this control instead of passing it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const [name, source] of THE_WATCHED_RUNS) {
///   expect(source).toContain('child.id()');
///   source.split('\n').forEach((line, i) => { if (!line.trimStart().startsWith('//')) expect(line).not.toContain('lock_holder_records'); });
/// }
/// ```
#[test]
fn no_library_file_names_the_lock_records_of_a_child() {
    // What:     the two files of this library's watched runs, each beside the name a failure prints for it.
    // Why:      a list of pairs keeps the file's name and its text together, so a finding says which file it read.
    //           `&[&str]` rather than `[&str; 2]`: `source_guard/lists_are_slices_tests.rs` refuses a text list
    //           whose length is a number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const THE_WATCHED_RUNS: [string, string][] = [['child_watch_one_shot_run.rs', <its text>], ['child_watch_output_watched_on_the_runtime.rs', <its text>]];
    // ```
    const THE_WATCHED_RUNS: &[(&str, &str)] = &[
        (
            "child_watch_one_shot_run.rs",
            include_str!("child_watch_one_shot_run.rs"),
        ),
        (
            "child_watch_output_watched_on_the_runtime.rs",
            include_str!("child_watch_output_watched_on_the_runtime.rs"),
        ),
    ];
    // What:     the program file's last path segment, which no code line of either watched run may name.
    // Why:      the split's check reads a use of a file by the module its path names, and this is that module's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const THE_PROGRAMS_RECORD = 'lock_holder_records';
    // ```
    const THE_PROGRAMS_RECORD: &str = "lock_holder_records";
    for (name, source) in THE_WATCHED_RUNS {
        // The anchor: a file that moved or emptied holds no note, and this control then read no watched run.
        assert!(
            source.contains("child.id()"),
            "{name} holds no note of a started child, so this control read no watched run"
        );
        for (index, line) in source.lines().enumerate() {
            // A line whose first characters are `//` is no code line, so the module a comment names is no use.
            if line.trim_start().starts_with("//") {
                continue;
            }
            assert!(
                !line.contains(THE_PROGRAMS_RECORD),
                "{name}:{} names the program's record of a started child, so this library cannot stand alone",
                index + 1
            );
        }
    }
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
            StepBound::EndAt(OBJECT_STEP_CEILING),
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
        StepBound::EndAt(OBJECT_STEP_CEILING),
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
