#![cfg(unix)]

//! What:
//! Checks the worker's painting of a prompt's reserved rows for bash and PowerShell on Linux:
//! a late result paints the rows above the prompt row and restores the cursor,
//! a layout needing more rows than reserved inserts those rows and records the larger need,
//! and nothing is painted after the shell's liveness pipe closes.
//! Why:
//! These are the painting promises in the accepted design,
//! and only real worker bytes through a pseudo-terminal show them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/painting_the_reserved_rows.test.ts
//! ```

use monochromatic_empty_home as _;

mod painting_the_reserved_rows_fixtures;

/// Import the hang limit every test of this repository waits under.
/// What:
/// `monochromatic_waiting_in_tests` is this repository's own library for tests that wait.
/// `A_HANG` is how long a test waits for something that has to come before it says that it never came.
/// Why:
/// The waits here are for real shells and processes,
/// and on a busy computer PowerShell alone took longer than the ten seconds these tests once gave it.
/// A test that passes never waits longer than it has to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { A_HANG } from '../../../waiting-in-tests/core-rust/src/lib.ts';
/// ```
use monochromatic_waiting_in_tests::A_HANG;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Tests build paths inside the fixture and quote them into the sourced shell command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the time span type.
/// What:
/// `Duration` is a span of time used for bounded waits and quiet collection.
/// Why:
/// Every wait in these tests has a deadline and the quiet span proves no late paint arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout uses milliseconds.
/// ```
use std::time::Duration;

/// Import the state reader.
/// What:
/// `read_kept_state` reads one folder's row counts and kept last values.
/// Why:
/// The cut test checks the worker recorded the larger row need in the folder's state file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptState } from '../src/keeping_what_a_folder_needed/reading_and_writing_a_folders_state.ts';
/// ```
use async_prompt::keeping_what_a_folder_needed::reading_and_writing_a_folders_state::read_kept_state;

/// Import the shell enum.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell.
/// Why:
/// One test checks which shells the worker paints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PromptShell } from '../src/making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the paint byte builder.
/// What:
/// `paint_bytes` turns rendered rows into the cursor-save-to-restore bytes.
/// Why:
/// Unit tests check the sequence never paints past the reserved rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { paintBytes } from '../src/running_a_prompt_worker/bytes_that_paint_the_reserved_rows.ts';
/// ```
use async_prompt::running_a_prompt_worker::bytes_that_paint_the_reserved_rows::paint_bytes;

/// Import the shell choice.
/// What:
/// `worker_paints_the_prompt` says which shells the worker paints for.
/// Why:
/// Unit tests check that it leaves the other shells unpainted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { workerPaintsThePrompt } from '../src/running_a_prompt_worker/painting_the_reserved_rows.ts';
/// ```
use async_prompt::running_a_prompt_worker::painting_the_reserved_rows::worker_paints_the_prompt;

/// Import the check for readline's key wait.
/// What:
/// `is_a_wait_for_a_key` says whether a name from `/proc/<pid>/wchan` is bash waiting for a key.
/// Why:
/// One test gives it the names different kernels use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAWaitForAKey } from '../src/running_a_prompt_worker/telling_the_shell_process_from_its_ancestors.ts';
/// ```
#[cfg(target_os = "linux")]
use async_prompt::running_a_prompt_worker::telling_the_shell_process_from_its_ancestors::is_a_wait_for_a_key;

/// Import the fixture types and helpers.
/// What:
/// `PaintedPromptScratch` makes disposable folders and a real bash pty session;
/// `paint_sequences`,
/// `find_bytes`,
/// `contains_bytes_after` and `wait_until` read bytes and bound waits.
/// Why:
/// Every test uses disposable folders and real terminal bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PaintedPromptScratch, PROMPT_TEXT, paintSequences, findBytes, containsBytesAfter, waitUntil } from './painting_the_reserved_rows_fixtures/mod.ts';
/// ```
use crate::painting_the_reserved_rows_fixtures::{
    PROMPT_TEXT,
    PaintedPromptScratch,
    contains_bytes_after,
    find_bytes,
    paint_sequences,
    wait_until,
};

/// What:
/// Wraps one path in single quotes for a bash command line.
/// `Path` is borrowed;
/// `String` is the owned quoted text (sibling:
/// `&str`,
/// borrowed).
/// Why:
/// The sourced start script and its output file paths must reach bash as whole arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotePath(path: string): string { return `'${path}'`; }
/// ```
fn quote_path(path: &Path) -> String {
    // `format!` wraps the displayed path in single quotes.
    return format!("'{}'", path.display());
}

/// What:
/// Builds the sourced command that starts a painted worker in the interactive shell.
/// `extra_options` is borrowed command-line text appended after the fixed options (sibling:
/// owned `String`).
/// Why:
/// The shell must keep the liveness pipe open and give the worker the painting values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startCommand(script: string, binary: string, outputFile: string, width: number, rows: number, extraOptions: string): string
/// ```
fn start_command(
    scratch: &PaintedPromptScratch,
    output_file: &Path,
    window_width: usize,
    reserved_rows: usize,
    extra_options: &str,
) -> String {
    // `binary` is the built async-prompt program Cargo made for tests.
    let binary: &str = env!("CARGO_BIN_EXE_async-prompt");
    // `format!` builds the `source` line with positional values and options for `start`.
    let command: String = format!(
        ". {} {} {} --shell bash --window-width {window_width} --reserved-rows {reserved_rows} --exit-status 0 --background-jobs 0{extra_options}",
        quote_path(scratch.start_script()),
        quote_path(Path::new(binary)),
        quote_path(output_file),
    );
    return command;
}

/// What:
/// Waits for the start output file and returns the results folder path it names.
/// Why:
/// A test checks the worker removed that folder after the liveness pipe closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resultsFolderFromStartOutput(path: string): string
/// ```
fn results_folder_from_start_output(path: &Path) -> PathBuf {
    wait_until("start output file", A_HANG, || {
        return path.exists()
            && path
                .metadata()
                .map(|metadata| return metadata.len() > 0)
                .unwrap_or(false);
    });
    let text: String = std::fs::read_to_string(path).expect("read start output");
    return PathBuf::from(text.trim());
}

/// A late result reaches the reserved row and the cursor returns to where it was.
#[test]
fn a_late_result_is_painted_on_the_reserved_row_and_restores_the_cursor() {
    // `scratch` owns this test's disposable folders.
    let scratch: PaintedPromptScratch = PaintedPromptScratch::new("paint-late-result");
    let work: PathBuf = scratch.dir("work");
    // The marker file switches the slow segment on in the fixture folder.
    scratch.write_file(&work.join("slow-marker"), "");
    // The stand-in prints the one slow result text.
    scratch.write_stand_in("slow-tool", "printf 'LATE-RESULT'");
    scratch.write_configuration(
        r#"{
  "lines": [
    {"start": ["slow"], "end": []},
    {"start": ["shell"], "end": []}
  ],
  "segments": {
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#,
    );
    let mut bash = scratch.start_bash(&work, 40);
    bash.wait_for_bytes("initial prompt", PROMPT_TEXT.as_bytes(), A_HANG);
    let start_output: PathBuf = scratch.path().join("start-output");
    let command: String = start_command(&scratch, &start_output, 40, 1, "");
    bash.send_line(&command);
    // Wait for the worker's paint sequence to start arriving, then let it finish.
    bash.wait_for_bytes("first paint sequence", b"\x1b7\x1b[1A", A_HANG);
    bash.collect_for(Duration::from_millis(200));
    let paints = paint_sequences(bash.collected());
    assert!(
        !paints.is_empty(),
        "the worker wrote no paint sequence; collected: {}",
        String::from_utf8_lossy(bash.collected())
    );
    let paint = &paints[0];
    assert_eq!(
        paint.moved_up_rows, 1,
        "the paint moved up to the one reserved row"
    );
    assert_eq!(paint.inserted_rows, 0, "no rows needed inserting");
    assert_eq!(
        paint.rows.len(),
        1,
        "the worker painted exactly the reserved row count"
    );
    assert!(
        paint.rows[0].contains("LATE-RESULT"),
        "the painted reserved row must hold the late result, got {:?}",
        paint.rows[0]
    );
    assert!(
        paint.raw.starts_with(b"\x1b7\x1b[1A\r"),
        "the paint must save the cursor and move up to the reserved row"
    );
    assert!(
        paint.raw.ends_with(b"\x1b8"),
        "the paint must end with the cursor restore"
    );
    assert!(
        !paint.raw.contains(&0x01) && !paint.raw.contains(&0x02),
        "a direct terminal paint must not carry Readline marker bytes"
    );
    let _output: Vec<u8> = bash.finish();
}

/// An early result waits for the next prompt row instead of painting over the previous command's output.
#[test]
fn an_early_result_waits_for_the_next_prompt_to_be_drawn() {
    // `scratch` owns this test's disposable folders.
    let scratch: PaintedPromptScratch = PaintedPromptScratch::new("paint-waits-for-prompt");
    // `work` is the folder the fixture shell and worker run in.
    let work: PathBuf = scratch.dir("work");
    // The marker file switches the slow segment on in the fixture folder.
    scratch.write_file(&work.join("slow-marker"), "");
    // The stand-in prints its result at once so the worker has it before the next prompt is drawn.
    scratch.write_stand_in("slow-tool", "printf 'EARLY-RESULT'");
    // The configuration draws the slow segment above the shell row.
    scratch.write_configuration(
        r#"{
  "lines": [
    {"start": ["slow"], "end": []},
    {"start": ["shell"], "end": []}
  ],
  "segments": {
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#,
    );
    // `bash` is a real interactive bash on a pseudo-terminal.
    let mut bash = scratch.start_bash(&work, 40);
    // Wait for the initial prompt so readline owns the terminal before the command is typed.
    bash.wait_for_bytes("initial prompt", PROMPT_TEXT.as_bytes(), A_HANG);
    // `start_output` is the file the fixture script writes the results folder path into.
    let start_output: PathBuf = scratch.path().join("start-output");
    // `start` builds the sourced command that starts one painted worker.
    let start: String = start_command(&scratch, &start_output, 40, 1, "");
    // The command prints a previous output line, starts the worker, then sleeps before bash draws the next prompt;
    // the sleep is the planted delay that makes an early paint happen during command execution.
    let command: String = format!("printf 'PREVIOUS-COMMAND-OUTPUT\\n'; {start}; sleep 1");
    // `before_command` records where the terminal bytes of this command begin.
    let before_command: usize = bash.collected().len();
    bash.send_line(&command);
    // Wait for the next prompt to be drawn after the planted sleep finishes.
    let prompt_end: usize = bash.wait_for_bytes_after(
        "prompt after delayed command",
        before_command,
        PROMPT_TEXT.as_bytes(),
        A_HANG,
    );
    // `prompt_start` is where the next prompt's text begins.
    let prompt_start: usize = prompt_end - PROMPT_TEXT.len();
    // What:
    // `before_prompt` borrows the terminal bytes written between sending the command and the next prompt.
    // Why:
    // An early paint during the planted sleep lands in this span and would overwrite the previous output line.
    let before_prompt: &[u8] = &bash.collected()[before_command..prompt_start];
    assert!(
        find_bytes(before_prompt, b"PREVIOUS-COMMAND-OUTPUT").is_some(),
        "the previous command's output must be present before the next prompt; bytes: {}",
        String::from_utf8_lossy(before_prompt)
    );
    assert!(
        find_bytes(before_prompt, b"\x1b7").is_none(),
        "the worker painted before the next prompt was drawn; bytes before prompt: {}",
        String::from_utf8_lossy(before_prompt)
    );
    // Wait for the worker's paint sequence after that prompt.
    let _paint_end: usize =
        bash.wait_for_bytes_after("paint after the next prompt", prompt_end, b"\x1b7", A_HANG);
    let _output: Vec<u8> = bash.finish();
}

/// The worker paints the clock and duration at the prompt appearance time the shell noted.
#[test]
fn a_late_paint_uses_the_prompt_appearance_time_from_start() {
    // `scratch` owns this test's disposable folders.
    let mut scratch: PaintedPromptScratch = PaintedPromptScratch::new("paint-prompt-appeared-at");
    // An empty `TZ` is UTC, so the expected clock text does not depend on the machine's zone.
    scratch.set_variable("TZ", "");
    // `work` is the folder the shell runs in and whose slow marker switches the slow segment on.
    let work: PathBuf = scratch.dir("work");
    scratch.write_file(&work.join("slow-marker"), "");
    // The stand-in prints the one slow result text when the worker asks for it.
    scratch.write_stand_in("slow-tool", "printf 'LATE-RESULT'");
    scratch.write_configuration(
        r#"{
  "lines": [
    {"start": ["clock", "duration", "slow"], "end": []},
    {"start": ["shell"], "end": []}
  ],
  "segments": {
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#,
    );
    // `bash` is the real interactive shell with a controlling terminal.
    let mut bash = scratch.start_bash(&work, 80);
    bash.wait_for_bytes("initial prompt", PROMPT_TEXT.as_bytes(), A_HANG);
    // `start_output` receives the results folder path `start` prints.
    let start_output: PathBuf = scratch.path().join("start-output");
    // What:
    // The options fix both moments: the command started two seconds before the prompt appeared.
    // Why:
    // The painted row must show `22:13:20` and `2s` from those supplied times alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = startCommand(scratch, startOutput, 80, 1, ' --command-started-at 1699999998.5 --prompt-appeared-at 1700000000.5');
    // ```
    let command: String = start_command(
        &scratch,
        &start_output,
        80,
        1,
        " --command-started-at 1699999998.5 --prompt-appeared-at 1700000000.5",
    );
    bash.send_line(&command);
    bash.wait_for_bytes(
        "paint sequence with the supplied clock",
        b"\x1b7\x1b[1A",
        A_HANG,
    );
    bash.collect_for(Duration::from_millis(200));
    // `paints` are the worker's paint sequences seen on the terminal.
    let paints = paint_sequences(bash.collected());
    assert!(
        !paints.is_empty(),
        "the worker wrote no paint sequence; collected: {}",
        String::from_utf8_lossy(bash.collected())
    );
    // `painted_row` is the one reserved row the worker painted.
    let painted_row: &String = &paints[0].rows[0];
    assert!(
        painted_row.contains("LATE-RESULT"),
        "the painted row must hold the slow result, got {painted_row:?}"
    );
    assert!(
        painted_row.contains("22:13:20"),
        "the painted clock must use the supplied appearance time, got {painted_row:?}"
    );
    assert!(
        painted_row.contains("2s"),
        "the painted duration must count from the supplied appearance time, got {painted_row:?}"
    );
    let _output: Vec<u8> = bash.finish();
}

/// A late result paints even when `/proc/<pid>/wchan` is unreadable or reports zero.
#[test]
fn a_late_result_is_painted_when_wchan_is_unreadable_or_zero() {
    // What:
    // The test seam makes the worker read a forced wait channel instead of `/proc/<pid>/wchan`.
    // Why:
    // The real file is readable on this kernel, so a deterministic test stands in for another kernel or a sandbox.
    const FORCED_WAIT_CHANNEL_VARIABLE: &str = "ASYNC_PROMPT_TEST_WCHAN_READING";
    // `UNREADABLE_WAIT_CHANNEL_READING` stands in for a failed `/proc/<pid>/wchan` read.
    const UNREADABLE_WAIT_CHANNEL_READING: &str = "unreadable";
    // `ZERO_WAIT_CHANNEL_READING` stands in for a sandbox or kernel that reports `0`.
    const ZERO_WAIT_CHANNEL_READING: &str = "0";
    // Both readings make the bash wait unable to confirm readline's `do_select` symbol.
    let readings: [&str; 2] = [UNREADABLE_WAIT_CHANNEL_READING, ZERO_WAIT_CHANNEL_READING];
    for reading in readings {
        // `scratch` owns this case's disposable folders.
        let mut scratch: PaintedPromptScratch =
            PaintedPromptScratch::new(&format!("paint-wchan-{reading}"));
        // `reading` forces the worker's wait-channel read for this case.
        scratch.set_variable(FORCED_WAIT_CHANNEL_VARIABLE, reading);
        // `work` is the folder the fixture shell and worker run in.
        let work: PathBuf = scratch.dir("work");
        // The marker file switches the slow segment on in the fixture folder.
        scratch.write_file(&work.join("slow-marker"), "");
        // The stand-in answers after the next prompt is drawn so the result is late.
        scratch.write_stand_in("slow-tool", "sleep 0.4\nprintf 'LATE-RESULT'");
        // The configuration draws the slow segment above the shell row.
        scratch.write_configuration(
            r#"{
  "lines": [
    {"start": ["slow"], "end": []},
    {"start": ["shell"], "end": []}
  ],
  "segments": {
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#,
        );
        // `bash` is a real interactive bash on a pseudo-terminal.
        let mut bash = scratch.start_bash(&work, 40);
        bash.wait_for_bytes("initial prompt", PROMPT_TEXT.as_bytes(), A_HANG);
        // `start_output` is the file the fixture script writes the results folder path into.
        let start_output: PathBuf = scratch.path().join("start-output");
        // `start` builds the sourced command that starts one painted worker.
        let start: String = start_command(&scratch, &start_output, 40, 1, "");
        // `before_command` records where the terminal bytes of this command begin.
        let before_command: usize = bash.collected().len();
        bash.send_line(&start);
        // Wait for the prompt after `start` before looking for the late paint.
        let prompt_end: usize = bash.wait_for_bytes_after(
            "prompt before late paint",
            before_command,
            PROMPT_TEXT.as_bytes(),
            A_HANG,
        );
        // What:
        // `_paint_end` waits for the late result's paint sequence after that prompt.
        // Why:
        // Without a fallback the bash wait never sees `do_select` and the result is lost for the whole prompt.
        let _paint_end: usize = bash.wait_for_bytes_after(
            "late paint with an unavailable wait channel",
            prompt_end,
            b"\x1b7",
            A_HANG,
        );
        bash.collect_for(Duration::from_millis(200));
        // `paints` are the worker's paint sequences on the terminal.
        let paints = paint_sequences(bash.collected());
        assert!(
            !paints.is_empty(),
            "the worker wrote no paint sequence for wait channel {reading}"
        );
        assert!(
            paints[0].rows[0].contains("LATE-RESULT"),
            "the late result must be painted for wait channel {reading}, got {:?}",
            paints[0].rows[0]
        );
        let _output: Vec<u8> = bash.finish();
    }
}

/// A layout needing more rows than reserved inserts those rows and the state records the larger need.
#[test]
fn a_layout_needing_more_rows_inserts_rows_and_records_the_larger_need() {
    let scratch: PaintedPromptScratch = PaintedPromptScratch::new("paint-insert-row");
    let work: PathBuf = scratch.dir("work");
    scratch.write_file(&work.join("slow-marker"), "");
    scratch.write_stand_in("slow-tool", "printf 'LATE-RESULT'");
    // Two configured lines always need two rows, while this prompt reserves only one.
    scratch.write_configuration(
        r#"{
  "lines": [
    {"start": ["slow"], "end": []},
    {"start": ["shell"], "end": []}
  ],
  "segments": {
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#,
    );
    let mut bash = scratch.start_bash(&work, 40);
    bash.wait_for_bytes("initial prompt", PROMPT_TEXT.as_bytes(), A_HANG);
    let start_output: PathBuf = scratch.path().join("start-output");
    let command: String = start_command(&scratch, &start_output, 40, 0, "");
    bash.send_line(&command);
    bash.wait_for_bytes("insert paint sequence", b"\x1bD\x1b7\x1b[1A\x1b[1L", A_HANG);
    bash.collect_for(Duration::from_millis(200));
    let paints = paint_sequences(bash.collected());
    assert!(!paints.is_empty(), "the worker wrote no paint sequence");
    let paint = &paints[0];
    assert_eq!(
        paint.moved_down_rows, 1,
        "the worker moved down one row to make room"
    );
    assert_eq!(
        paint.moved_up_rows, 1,
        "the worker painted one row above the prompt"
    );
    assert_eq!(
        paint.inserted_rows, 1,
        "the worker inserted the missing row"
    );
    assert_eq!(paint.rows.len(), 1);
    assert!(
        paint.rows[0].contains("LATE-RESULT"),
        "the inserted row must hold the slow result, got {:?}",
        paint.rows[0]
    );
    assert!(
        !paint.rows[0].contains('…'),
        "the painted row must not carry a cut mark, got {:?}",
        paint.rows[0]
    );
    // The shared render records the two rows the layout needed at width 40.
    wait_until("state records the larger row need", A_HANG, || {
        let kept = read_kept_state(&work, &scratch.state_directory());
        return kept.rows_by_width.get(&40).copied() == Some(2);
    });
    let _output: Vec<u8> = bash.finish();
}

/// Nothing is painted after the shell closes the liveness pipe.
#[test]
fn nothing_is_painted_after_the_liveness_pipe_closes() {
    let mut scratch: PaintedPromptScratch = PaintedPromptScratch::new("paint-after-pipe-close");
    let work: PathBuf = scratch.dir("work");
    scratch.write_file(&work.join("slow-marker"), "");
    let slow_started: PathBuf = scratch.path().join("slow-started");
    let slow_trigger: PathBuf = scratch.path().join("slow-trigger");
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_SLOW_STARTED",
        slow_started.to_str().expect("started path is UTF-8"),
    );
    scratch.set_variable(
        "ASYNC_PROMPT_TEST_SLOW_TRIGGER",
        slow_trigger.to_str().expect("trigger path is UTF-8"),
    );
    // The slow stand-in writes its started marker and waits for a trigger before printing a result.
    scratch.write_stand_in(
        "slow-tool",
        "printf started > \"$ASYNC_PROMPT_TEST_SLOW_STARTED\"\nwhile [ ! -e \"$ASYNC_PROMPT_TEST_SLOW_TRIGGER\" ]; do sleep 0.01; done\nprintf 'AFTER-CLOSE-RESULT'",
    );
    scratch.write_configuration(
        r#"{
  "lines": [{"start": ["slow"], "end": []}],
  "segments": {
    "slow": {
      "when-folder-has": ["slow-marker"],
      "run": ["slow-tool"]
    }
  }
}"#,
    );
    let mut bash = scratch.start_bash(&work, 40);
    let prompt_start: usize = bash.wait_for_bytes("initial prompt", PROMPT_TEXT.as_bytes(), A_HANG);
    let start_output: PathBuf = scratch.path().join("start-output");
    let command: String = start_command(&scratch, &start_output, 40, 1, "");
    bash.send_line(&command);
    wait_until("slow stand-in started", A_HANG, || {
        return slow_started.exists();
    });
    let results_folder: PathBuf = results_folder_from_start_output(&start_output);
    bash.wait_for_bytes_after(
        "prompt after start",
        prompt_start,
        PROMPT_TEXT.as_bytes(),
        A_HANG,
    );
    let close_start: usize = bash.collected().len();
    bash.send_line("exec {holder}>&-");
    bash.wait_for_bytes_after(
        "prompt after closing the pipe",
        close_start,
        PROMPT_TEXT.as_bytes(),
        A_HANG,
    );
    let closed_position: usize = bash.collected().len();
    // Trigger the slow child after the close; a dead worker cannot paint its result.
    scratch.write_file(&slow_trigger, "go");
    bash.collect_for(Duration::from_millis(500));
    assert!(
        !contains_bytes_after(bash.collected(), closed_position, b"\x1b7"),
        "the worker painted after the liveness pipe closed; collected after close: {}",
        String::from_utf8_lossy(&bash.collected()[closed_position..])
    );
    wait_until("results folder removed after pipe close", A_HANG, || {
        return !results_folder.exists();
    });
    let _output: Vec<u8> = bash.finish();
}

/// The paint bytes paint the reserved rows and strip Readline markers when rows fit.
#[test]
fn paint_bytes_paints_reserved_rows_and_restores_the_cursor() {
    let rows: Vec<String> = vec![
        String::from("\u{1}\x1b[31mfirst\u{2}"),
        String::from("second"),
    ];
    let bytes: Vec<u8> = paint_bytes(&rows, 2);
    let paints = paint_sequences(&bytes);
    assert_eq!(paints.len(), 1, "one paint sequence is expected");
    let paint = &paints[0];
    assert_eq!(paint.moved_down_rows, 0);
    assert_eq!(paint.moved_up_rows, 2);
    assert_eq!(paint.inserted_rows, 0);
    assert_eq!(
        paint.rows,
        vec![String::from("first"), String::from("second")]
    );
    assert_eq!(paint.raw, bytes);
    assert!(bytes.starts_with(b"\x1b7\x1b[2A\r"));
    assert!(find_bytes(&bytes, b"\x1b[1B").is_some());
    assert!(bytes.ends_with(b"\x1b8"));
    assert!(!bytes.contains(&0x01) && !bytes.contains(&0x02));
}

/// Every row is erased before its text is written,
/// so no erase stands on a row's last column.
#[test]
fn no_erase_is_written_after_a_rows_text() {
    // `window_width` is the terminal's column count for the full-width row this test paints.
    // `usize` matches the length `String::repeat` takes (siblings: `u32`, `u64`).
    let window_width: usize = 40;
    // What:
    // `full_width_row` fills every column so the cursor has a wrap pending after its last character.
    // `String` is owned text (sibling: `&str`, borrowed).
    // Why:
    // OdyTTY erases from the cursor column even with a wrap pending, which erased the clock's last digit.
    let full_width_row: String = "x".repeat(window_width);
    // What:
    // `rows` holds the full-width row and a shorter row above the prompt row.
    // `Vec<String>` is a growable owned list (siblings: `&[String]`, borrowed; `[String; N]`, fixed).
    // Why:
    // Two rows let the test check both the move to the next row and the final cursor restore.
    let rows: Vec<String> = vec![full_width_row.clone(), String::from("second")];
    // `paint_bytes` builds the worker's complete paint sequence for these two rows.
    let bytes: Vec<u8> = paint_bytes(&rows, rows.len());
    // What:
    // `erase` is the CSI K sequence that erases from the cursor to the row's end.
    // `&[u8]` is borrowed bytes (sibling: `Vec<u8>`, owned).
    // Why:
    // The test checks where this sequence stands relative to each row's text.
    let erase: &[u8] = b"\x1b[K";
    // `erase_position` is where the first row's erase appears in the paint bytes.
    let erase_position: usize = find_bytes(&bytes, erase).expect("the first row must be erased");
    // `text_position` is where the full-width row's text appears in the paint bytes.
    let text_position: usize = find_bytes(&bytes, full_width_row.as_bytes())
        .expect("the full-width row text must be painted");
    assert!(
        erase_position < text_position,
        "a row's erase must come before its text; bytes: {:?}",
        String::from_utf8_lossy(&bytes)
    );
    // `after_full_width_row` borrows the paint bytes just after the full-width row's text.
    let after_full_width_row: &[u8] = &bytes[text_position + full_width_row.len()..];
    assert!(
        after_full_width_row.starts_with(b"\x1b[1B\r\x1b[K"),
        "no erase may follow the full-width row's text before the next row starts; bytes after text: {:?}",
        String::from_utf8_lossy(after_full_width_row)
    );
    // `second_position` is where the second row's text appears in the paint bytes.
    let second_position: usize =
        find_bytes(&bytes, b"second").expect("the second row text must be painted");
    // `after_second_row` borrows the paint bytes just after the second row's text.
    let after_second_row: &[u8] = &bytes[second_position + "second".len()..];
    assert_eq!(
        after_second_row,
        b"\x1b8",
        "no erase may follow the last row's text before the cursor restore; bytes: {:?}",
        String::from_utf8_lossy(&bytes)
    );
}

/// The paint bytes insert missing rows above the prompt row and strip Readline markers.
#[test]
fn paint_bytes_inserts_missing_rows_and_restores_the_cursor() {
    let rows: Vec<String> = vec![
        String::from("\u{1}\x1b[31mfirst\u{2}"),
        String::from("second"),
        String::from("third"),
    ];
    let bytes: Vec<u8> = paint_bytes(&rows, 2);
    let paints = paint_sequences(&bytes);
    assert_eq!(paints.len(), 1, "one paint sequence is expected");
    let paint = &paints[0];
    assert_eq!(paint.moved_down_rows, 1);
    assert_eq!(paint.moved_up_rows, 3);
    assert_eq!(paint.inserted_rows, 1);
    assert_eq!(
        paint.rows,
        vec![
            String::from("first"),
            String::from("second"),
            String::from("third")
        ]
    );
    assert_eq!(paint.raw, bytes);
    assert!(bytes.starts_with(b"\x1bD\x1b7\x1b[3A\x1b[1L\r"));
    assert!(find_bytes(&bytes, b"\x1b[1B").is_some());
    assert!(bytes.ends_with(b"\x1b8"));
    assert!(!bytes.contains(&0x01) && !bytes.contains(&0x02));
}

/// Only bash and PowerShell on Linux are painted by the worker.
#[test]
fn only_bash_and_powershell_on_linux_are_painted() {
    let linux: bool = cfg!(target_os = "linux");
    assert_eq!(worker_paints_the_prompt(PromptShell::Bash), linux);
    assert_eq!(worker_paints_the_prompt(PromptShell::PowerShell), linux);
    assert!(!worker_paints_the_prompt(PromptShell::Zsh));
    assert!(!worker_paints_the_prompt(PromptShell::Fish));
}

/// Readline's key wait is known under both of its kernel functions,
/// with and without the ending a compiler adds,
/// and no other wait is taken for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the names of a key wait', () => { /* ... */ });
/// ```
#[cfg(target_os = "linux")]
#[test]
fn a_key_wait_is_known_by_every_name_a_kernel_gives_it() {
    // The third name is the one an outside reviewer's Linux 6.18 gave on 2026-12-23.
    for name in [
        "do_select",
        "poll_schedule_timeout",
        "poll_schedule_timeout.constprop.0",
        "do_select.isra.0",
    ] {
        assert!(is_a_wait_for_a_key(name), "{name} is a wait for a key");
    }
    // `0` is what the kernel shows for a running process or a hidden name.
    for name in [
        "",
        "0",
        "do_wait",
        "do_selection",
        "wait_woken",
        "anon_pipe_read",
    ] {
        assert!(!is_a_wait_for_a_key(name), "{name:?} is no wait for a key");
    }
}
