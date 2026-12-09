//! Controls for the one-shot watched run that ends at a ceiling (`StepBound::EndAt`):
//! its output is read through pipes on the
//!  runtime and comes back whole,
//! a call from inside the runtime is refused before a child starts,
//! no descriptor stays open
//!  after a run,
//! and the run no longer waits for the child with a blocking call of the standard library.
#![cfg(unix)]

use super::*;
use crate::starting_programs_catching_signals_and_keeping_their_output::child_output_kept_in_files::STEP_OUTPUT_LIMIT;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
use crate::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_run::output_watched;
use crate::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::StepBound;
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
        cadence: crate::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence {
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
        None,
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
    let inner: std::io::Result<Output> = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(async {
        return output_watched(
            &mut shell(line.as_str()),
            "a step started from inside the runtime",
            long_window_terms(),
            StepBound::EndAt(A_CEILING),
            None,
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
///  (`monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support`),
/// where no other control's thread opens or closes a descriptor beside the count
/// (issue 6511).
#[test]
fn a_run_leaves_no_descriptor_open() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_run_leaves_no_descriptor_open",
        || {
            // The first run builds the runtime and its reactor, whose own descriptors stay for the life of the process.
            output_watched(
                &mut shell("exit 0"),
                "the warm-up",
                long_window_terms(),
                StepBound::EndAt(A_CEILING),
                None,
            )
            .expect("the warm-up ran");
            let before: usize = open_descriptors();
            for _ in 0..3 {
                output_watched(
                    &mut shell("printf out; printf err >&2"),
                    "a run to its end",
                    long_window_terms(),
                    StepBound::EndAt(A_CEILING),
                    None,
                )
                .expect("the run");
            }
            let terms: WatchTerms = WatchTerms {
                limit: Duration::from_millis(300),
                cadence: crate::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence {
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
                None,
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
///  `lock_holder_records`,
///  the program's record of the children this process started.
/// Why:
///  The plan lifts the files the placement data puts in `starting-and-watching-programs` into a library that must
///  stand alone,
///  and the split's check refuses a library file that names a program file
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  section "The crate split").
///  The watched run starts the child and takes the note of that child from its caller as a value,
///  so these two files name no program file and the library can stand.
/// Scope:
///  the two files this library's watched runs stand in,
///  each named here and read with `include_str!`:
///  `child_watch_one_shot_run.rs` and `child_watch_output_watched_on_the_runtime.rs`.
///  What it cannot see:
///  a third release file the placement data puts in this library that names the same module,
///  because this control reads two files by name rather than the data,
///  and the data's keys keep the level `native/` the tree no longer has;
///  and a line whose first characters are `//` is no code line,
///  so a module named only in a comment is no finding.
/// Anchor:
///  each file's text must hold `child.id()`,
///  the number every note of a started child is given,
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
///  The note of a started step is written while the cell the caller publishes its child into still holds nothing,
///  and the number the note is given is the child the run started.
/// Why:
///  The record of the children this process started is what explains a lock a killed Git left behind,
///  and the note must stand before the cell can hand the child's number to a client that ends it:
///  an abandon signals the number it finds in the cell,
///  and a note written after that signal names a process that has already exited,
///  for which the platform reports no birth identity,
///  so the note is dropped and the record explains nothing (issue 6535).
///  The step prints the number of the process the run started,
///  so the number the note was given is proved to be that child's and not another one's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cell = 0; const seen = { cell: -1, pid: 0 };
/// const out = await run(echoPidStep, { note: { noteTheChildStarted(pid) { seen.cell = cell; seen.pid = pid; } }, startedChild: { cell, abandoned: -7 } });
/// expect(seen.cell).toBe(0); expect(String(seen.pid)).toBe(out.stdout.trim());
/// ```
#[test]
fn the_note_of_a_started_step_is_written_before_its_child_is_published() {
    use crate::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::NoteTheChildStarted;
    use crate::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_run::TheChildACallerWatches;
    use std::sync::Arc;
    use std::sync::atomic::AtomicI32;
    use std::sync::atomic::Ordering;

    /// What:
    ///  The note value this control hands the run,
    ///  which keeps what the run asked it to note and what the cell held at that moment.
    /// Why:
    ///   The run writes the note and never reads it back,
    ///  so this value alone can show the note's order against the publication.
    struct TheNoteThisControlKeeps {
        /// The cell the run publishes the number of the child it started into.
        cell: Arc<AtomicI32>,
        /// What that cell held when the note was written.
        seen_cell: Arc<AtomicI32>,
        /// The number the note was asked to write.
        seen_pid: Arc<AtomicI32>,
    }

    /// What:
    ///  The note `TheNoteThisControlKeeps` writes,
    ///  which keeps both answers in the control's own cells.
    /// Why:
    ///   The run calls this between the child's start and the publication of its number,
    ///  so the cell still holding nothing here is the order the record needs.
    impl NoteTheChildStarted for TheNoteThisControlKeeps {
        /// Keep the cell as it stands and the number the run asked to note.
        fn note_the_child_started(
            &self,
            pid: u32,
        ) {
            self.seen_cell
                .store(self.cell.load(Ordering::SeqCst), Ordering::SeqCst);
            self.seen_pid
                .store(i32::try_from(pid).unwrap_or(i32::MAX), Ordering::SeqCst);
        }
    }

    /// The word both cells hold before anything is written,
    /// and the word a cell holds when no child is published.
    const NOTHING_PUBLISHED: i32 = 0;
    /// A word the note's cell starts at,
    /// which is neither the empty cell nor a number any process has,
    /// so a note the run never wrote leaves it there.
    const NO_NOTE_WAS_WRITTEN: i32 = -1;
    /// A word no process number is,
    /// so the cell never holds the abandoned marker and the step runs its whole length.
    const NO_ABANDON: i32 = -7;
    // What:     the cell the run publishes its child into, and the two answers the note value keeps.
    // Why:      the control reads the cell's content at the moment of the note, so both must outlive the run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cell = atomic(0); const seenCell = atomic(-1); const seenPid = atomic(0);
    // ```
    let cell: Arc<AtomicI32> = Arc::new(AtomicI32::new(NOTHING_PUBLISHED));
    let seen_cell: Arc<AtomicI32> = Arc::new(AtomicI32::new(NO_NOTE_WAS_WRITTEN));
    let seen_pid: Arc<AtomicI32> = Arc::new(AtomicI32::new(NO_NOTE_WAS_WRITTEN));
    // What:     the value the run is handed, which writes the note the record of started children is made of.
    // Why:      the run takes it as a value, so the library names no record and the note keeps its place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const note: NoteTheChildStarted = { noteTheChildStarted(pid) { seenCell.value = cell.value; seenPid.value = pid; } };
    // ```
    let note: Arc<dyn NoteTheChildStarted> = Arc::new(TheNoteThisControlKeeps {
        cell: Arc::clone(&cell),
        seen_cell: Arc::clone(&seen_cell),
        seen_pid: Arc::clone(&seen_pid),
    });
    // What:     the step prints the number of the process the run started, which is the number the note must get.
    // Why:      the note's own answer alone cannot say the number is that child's rather than another process's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = shell('echo $$');
    // ```
    let mut command: Command = shell("echo $$");
    let output: Output = crate::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_run::output_watched_within_for_a_stop(
        &mut command,
        "a step whose start is noted",
        "a step whose start is noted",
        long_window_terms(),
        true,
        StepBound::EndAt(A_CEILING),
        false,
        None,
        Some(note),
        Some(TheChildACallerWatches {
            cell: &cell,
            abandoned: NO_ABANDON,
        }),
    )
    .expect("the step ran to its end");
    assert_eq!(
        seen_cell.load(Ordering::SeqCst),
        NOTHING_PUBLISHED,
        "the note was written while the cell still held no child: a note written after the publication names a process a client may already have ended"
    );
    let started: i32 = String::from_utf8_lossy(output.stdout.as_slice())
        .trim()
        .parse()
        .expect("the step printed the number of the process the run started");
    assert_eq!(
        seen_pid.load(Ordering::SeqCst),
        started,
        "the note was asked to write the number of the child the run started"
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
    use crate::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_run::TheChildACallerWatches;
    use std::os::unix::process::ExitStatusExt;
    use std::sync::Arc;
    use std::sync::atomic::AtomicI32;
    /// The word one control states as its own,
    /// which is no number a process has.
    const THE_CALLERS_WORD: i32 = 7;
    let abandoned_cell: Arc<AtomicI32> = Arc::new(AtomicI32::new(THE_CALLERS_WORD));
    let abandoned: Output =
        crate::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_run::output_watched_within_for_a_stop(
            &mut shell("sleep 0.2; exit 0"),
            "an abandoned step",
            "an abandoned step",
            long_window_terms(),
            true,
            StepBound::EndAt(A_CEILING),
            false,
            None,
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
    let ran: Output = crate::watching_a_started_program_until_it_stops_making_progress::child_watch_one_shot_run::output_watched_within_for_a_stop(
        &mut shell("sleep 0.2; exit 0"),
        "a kept step",
        "a kept step",
        long_window_terms(),
        true,
        StepBound::EndAt(A_CEILING),
        false,
        None,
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
