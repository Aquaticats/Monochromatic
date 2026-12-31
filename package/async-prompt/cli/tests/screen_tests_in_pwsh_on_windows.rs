#![cfg(windows)]
//! What:
//! Checks what a person sees and what processes run in a real interactive PowerShell on Windows
//! with the async-prompt hook from `async-prompt init pwsh`:
//! a slow result repaints with no key pressed,
//! typed text stays,
//! Enter,
//! an empty Enter and the shell's exit leave no worker process behind,
//! and a command of several lines keeps its worker until the line is accepted.
//! Why:
//! The accepted design promises those screen and process outcomes for PowerShell on Windows,
//! and only real ConPTY bytes,
//! an emulated terminal and real processes show them.

use monochromatic_empty_home as _;

mod windows_powershell_hook_fixtures;

/// Import the screen snapshot type.
/// What:
/// `ScreenSnapshot` holds one moment's screen rows and cursor position.
/// Why:
/// The tests read rows and the cursor to check prompts,
/// results and typed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScreenSnapshot } from './windows_powershell_hook_fixtures/mod.ts';
/// ```
use crate::windows_powershell_hook_fixtures::ScreenSnapshot;

/// Import the screen session type.
/// What:
/// `ScreenSession` types keys,
/// waits on screens and finishes the real PowerShell.
/// Why:
/// Every test drives a real shell through its pseudo-console.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScreenSession } from './windows_powershell_hook_fixtures/mod.ts';
/// ```
use crate::windows_powershell_hook_fixtures::ScreenSession;

/// Import the disposable Windows fixture type.
/// What:
/// `WindowsPwshScratch` makes disposable folders,
/// a copied program and an environment.
/// Why:
/// No test touches a real home,
/// configuration or running worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPwshScratch } from './windows_powershell_hook_fixtures/mod.ts';
/// ```
use crate::windows_powershell_hook_fixtures::WindowsPwshScratch;

/// Import the helper test names and syntax.
/// What:
/// `RESULT_HELPER_TEST_NAME`,
/// `STAY_ALIVE_HELPER_TEST_NAME`,
/// `GRANDCHILD_HELPER_TEST_NAME` name the spawned helper tests;
/// `RESULT_MARKER` prefixes the result text;
/// `SLOW_SWITCH_VARIABLE` and `SLOW_VALUE_VARIABLE` configure the helpers.
/// Why:
/// The configuration runs the test binary itself as its slow segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './windows_powershell_hook_fixtures/mod.ts';
/// ```
use crate::windows_powershell_hook_fixtures::{
    RESULT_HELPER_TEST_NAME,
    RESULT_MARKER,
    SLOW_SWITCH_VARIABLE,
    SLOW_VALUE_VARIABLE,
    STAY_ALIVE_HELPER_TEST_NAME,
    SlowProcesses,
    WAIT_LIMIT,
    WORK_FOLDER_NAME,
    helper_run_json,
    process_is_alive,
    run_result_segment_if_asked,
    run_stay_alive_segment_if_asked,
    slow_processes,
    wait_for_file,
    wait_for_processes_ended,
    wait_for_slow_processes,
    wait_until,
};

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path and `PathBuf` owns its text.
/// Why:
/// Tests hold marker paths and pass borrowed paths to fixture helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// Gives this test binary's path.
/// Why:
/// The slow segment commands run this binary as their helper tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function testExecutable(): string { return process.execPath; }
/// ```
fn test_executable() -> PathBuf {
    // `std::env::current_exe()` returns the running test binary path.
    return std::env::current_exe().expect("find the Windows screen test binary");
}

/// What:
/// Builds one segment JSON object with its switch,
/// command and result output pattern.
/// Why:
/// Both slow segment configurations share the same JSON shape and escaping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function segmentJson(runJson: string, outputPattern?: string): string
/// ```
fn segment_json(
    run_json: &str,
    output_pattern: Option<&str>,
) -> String {
    // `pattern_field` adds the per-segment output pattern when the segment prints a marked result.
    let pattern_field: String = match output_pattern {
        // `Some(pattern)` writes the output-pattern field as a JSON string.
        Some(pattern) => format!(
            ", \"output-pattern\": {}",
            serde_json::to_string(pattern).expect("serialize output pattern")
        ),
        // `None` writes no output-pattern field.
        None => String::new(),
    };
    return format!(
        "{{\"when-env\": [\"{SLOW_SWITCH_VARIABLE}\"], \"run\": {run_json}{pattern_field}}}"
    );
}

/// What:
/// Builds the configuration with both the triggered result segment and the stay-alive segment.
/// Why:
/// The result test needs the stay-alive segment to keep the worker and its results folder alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resultAndKeepConfiguration(testExecutable: string): string
/// ```
fn result_and_keep_configuration(test_executable: &Path) -> String {
    // `result_run` is the JSON command array for the triggered result helper.
    let result_run: String = helper_run_json(test_executable, RESULT_HELPER_TEST_NAME);
    // `keep_run` is the JSON command array for the stay-alive helper.
    let keep_run: String = helper_run_json(test_executable, STAY_ALIVE_HELPER_TEST_NAME);
    // `pattern` keeps only the marked result line from the result helper's output.
    let pattern: String = format!("{RESULT_MARKER}([^\\r\\n]*)");
    // `result_segment` and `keep_segment` are the two configured segments.
    let result_segment: String = segment_json(&result_run, Some(&pattern));
    let keep_segment: String = segment_json(&keep_run, None);
    return format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "slow", "keep"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {result_segment},
    "keep": {keep_segment}
  }}
}}"#
    );
}

/// What:
/// Builds the configuration with only the stay-alive segment.
/// Why:
/// The ending tests need one worker tree that stays alive until a new prompt or shell exit ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepOnlyConfiguration(testExecutable: string): string
/// ```
fn keep_only_configuration(test_executable: &Path) -> String {
    // `keep_run` is the JSON command array for the stay-alive helper.
    let keep_run: String = helper_run_json(test_executable, STAY_ALIVE_HELPER_TEST_NAME);
    // `keep_segment` is the one configured segment.
    let keep_segment: String = segment_json(&keep_run, None);
    return format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "keep"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "keep": {keep_segment}
  }}
}}"#
    );
}

/// What:
/// Finds the lowest row holding PowerShell's shell marker and prompt character.
/// Why:
/// The current prompt is the lowest such row,
/// and its row above holds the segment row.
fn prompt_row(snapshot: &ScreenSnapshot) -> Option<usize> {
    // `rposition` looks from the bottom of the screen for the current prompt row.
    return snapshot
        .rows
        .iter()
        .rposition(|row| return row.contains("pw") && row.contains('❯'));
}

/// What:
/// Waits for the hook's rendered prompt with the working folder on the row above the prompt row.
/// Why:
/// Every test begins after PowerShell has drawn the hooked prompt and placed the cursor there.
fn wait_for_hooked_prompt(session: &mut ScreenSession) -> ScreenSnapshot {
    return session.wait_for_screen(
        "hooked PowerShell prompt in the work folder",
        WAIT_LIMIT,
        |screen| {
            // `row` is the current prompt row, or `None` before the prompt is drawn.
            let Some(row) = prompt_row(screen) else {
                return false;
            };
            // `folder_above` asks whether the row directly above the prompt row shows the work folder.
            let folder_above: bool = row
                .checked_sub(1)
                .and_then(|index| return screen.rows.get(index))
                .is_some_and(|line| return line.contains(WORK_FOLDER_NAME));
            // `cursor_on_prompt` asks whether the cursor waits on that prompt row.
            let cursor_on_prompt: bool = screen.cursor_row == row;
            return folder_above && cursor_on_prompt;
        },
    );
}

/// What:
/// Waits until a different worker tree's line appears after one known worker number.
/// Why:
/// A new prompt starts its own worker,
/// so the test waits for a second worker number distinct from the first.
fn wait_for_next_worker_tree(
    pids_path: &Path,
    previous_worker: u32,
    expected_count: usize,
) -> SlowProcesses {
    // `wait_until` waits for the marker to hold a new line with a different worker number.
    wait_until("the next prompt's worker tree marker line", || {
        // `processes` is the current list of complete lines in the marker.
        let processes: Vec<SlowProcesses> = slow_processes(pids_path);
        if processes.len() < expected_count {
            return false;
        }
        return processes[expected_count - 1].worker != previous_worker;
    });
    // `slow_processes(pids_path)` reads the finished list after the wait.
    let processes: Vec<SlowProcesses> = slow_processes(pids_path);
    return processes[expected_count - 1];
}

/// What:
/// The test entry point the configuration runs as the triggered result slow segment.
/// Why:
/// One helper test runs in a fresh test binary and prints the configured result after its trigger.
#[test]
fn windows_powershell_hook_helper_result_segment() {
    // `run_result_segment_if_asked` returns immediately in an ordinary test sweep.
    run_result_segment_if_asked();
}

/// What:
/// The test entry point the configuration runs as the stay-alive slow segment.
/// Why:
/// One helper test records its worker tree and stays alive until the worker's job object ends it.
#[test]
fn windows_powershell_hook_helper_stay_alive_segment() {
    // `run_stay_alive_segment_if_asked` also plays the grandchild role when its variable is set.
    run_stay_alive_segment_if_asked();
}

/// What:
/// The test entry point the stay-alive helper runs as its grandchild.
/// Why:
/// The grandchild proves the worker's job object ends processes below the direct child.
#[test]
fn windows_powershell_hook_helper_grandchild() {
    // `run_stay_alive_segment_if_asked` sees the grandchild variable and waits until the job ends it.
    run_stay_alive_segment_if_asked();
}

/// A slow segment's result appears with no key pressed and the typed text stays on the prompt row.
#[test]
fn a_slow_result_appears_with_no_key_pressed_and_typed_text_stays() {
    // `scratch` owns this test's disposable home, folders and environment.
    let mut scratch: WindowsPwshScratch = WindowsPwshScratch::new("windows-result-appears");
    // `test_executable` is this test binary run as the configured slow helper.
    let test_executable: PathBuf = test_executable();
    // `scratch.write_configuration` writes the result and stay-alive segment configuration.
    scratch.write_configuration(&result_and_keep_configuration(&test_executable));
    // `result_text` is the exact value the triggered helper prints.
    let result_text: &str = "ARRIVED-RESULT";
    scratch.set_variable(SLOW_VALUE_VARIABLE, result_text);
    // `started`, `trigger` and `pids_path` are the marker files the helpers use.
    let started: PathBuf = scratch.result_started();
    let trigger: PathBuf = scratch.result_trigger();
    let pids_path: PathBuf = scratch.slow_pids();
    // `session` is the live PowerShell with the hook loaded on a wide terminal.
    let mut session: ScreenSession = scratch.start_shell(400);
    wait_for_hooked_prompt(&mut session);
    // Wait until both slow helpers have started and the stay-alive helper has recorded its tree.
    wait_for_file("result slow segment started", &started);
    let processes: SlowProcesses = wait_for_slow_processes(&pids_path, 1)[0];
    assert!(
        process_is_alive(processes.worker)
            && process_is_alive(processes.helper)
            && process_is_alive(processes.grandchild),
        "the worker tree is alive while the prompt waits"
    );
    // Type text without pressing Enter, so PSReadLine holds it on the prompt row.
    session.send("echo kept");
    let typed_screen: ScreenSnapshot =
        session.wait_for_screen("typed text on the prompt row", WAIT_LIMIT, |screen| {
            // `row` is the current prompt row.
            let Some(row) = prompt_row(screen) else {
                return false;
            };
            // `line` is the prompt row's text.
            let line: &String = &screen.rows[row];
            let text_matches: bool = line.contains("echo kept");
            let cursor_matches: bool =
                screen.cursor_row == row && screen.cursor_column == line.chars().count();
            return text_matches && cursor_matches;
        });
    let row_index: usize = prompt_row(&typed_screen).expect("the typed prompt row exists");
    let typed_prompt_text: String = typed_screen.rows[row_index].clone();
    let typed_cursor: (usize, usize) = (typed_screen.cursor_row, typed_screen.cursor_column);
    // Trigger the slow result while the typed text waits; no key is sent after this point.
    scratch.write_file(&trigger, "go");
    let after_result: ScreenSnapshot =
        session.wait_for_screen("slow result above the typed text", WAIT_LIMIT, |screen| {
            // `row` is the current prompt row.
            let Some(row) = prompt_row(screen) else {
                return false;
            };
            // `prompt_unchanged` asks whether the prompt row and typed text stayed exactly the same.
            let prompt_unchanged: bool = row == row_index
                && screen
                    .rows
                    .get(row)
                    .is_some_and(|line| return line == &typed_prompt_text);
            // `cursor_unchanged` asks whether the cursor returned to the typed text's end.
            let cursor_unchanged: bool = (screen.cursor_row, screen.cursor_column) == typed_cursor;
            // `segment_row` is the row directly above the prompt row.
            let segment_row: Option<&String> = row
                .checked_sub(1)
                .and_then(|index| return screen.rows.get(index));
            // `result_on_segment_row` asks whether the segment row shows the fresh result.
            let result_on_segment_row: bool = segment_row.is_some_and(|line| {
                return line.contains(WORK_FOLDER_NAME) && line.contains(result_text);
            });
            return prompt_unchanged && cursor_unchanged && result_on_segment_row;
        });
    assert_eq!(
        after_result.rows[row_index],
        typed_prompt_text,
        "the prompt row and typed text must stay intact; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        (after_result.cursor_row, after_result.cursor_column),
        typed_cursor,
        "the cursor must return to the typed text's end"
    );
    assert_eq!(
        prompt_row(&after_result),
        Some(row_index),
        "there must be one current prompt row in its place; screen:\n{}",
        after_result.text()
    );
    // The typed text is still on the line, so a typed `exit` would join it and end nothing:
    // the shell is ended from outside, which closes its pipe, and the stay-alive worker tree ends.
    let _output: Vec<u8> = session.end_shell_process();
    wait_for_processes_ended("the worker tree after the shell exits", processes);
}

/// Enter on a complete command ends the previous prompt's worker and no process of that tree is left.
#[test]
fn entering_a_command_ends_the_previous_prompts_worker() {
    // `scratch` owns this test's disposable home, folders and environment.
    let scratch: WindowsPwshScratch = WindowsPwshScratch::new("windows-enter-ends-worker");
    // `scratch.write_configuration` writes the one stay-alive segment configuration.
    scratch.write_configuration(&keep_only_configuration(&test_executable()));
    // `pids_path` is the marker where each prompt's stay-alive helper appends its worker tree.
    let pids_path: PathBuf = scratch.slow_pids();
    // `session` is the live PowerShell with the hook loaded.
    let mut session: ScreenSession = scratch.start_shell(400);
    wait_for_hooked_prompt(&mut session);
    let first: SlowProcesses = wait_for_slow_processes(&pids_path, 1)[0];
    assert!(
        process_is_alive(first.worker)
            && process_is_alive(first.helper)
            && process_is_alive(first.grandchild),
        "the first worker tree is alive before Enter"
    );
    // Type and accept a complete command; the Enter handler must close the first worker's stdin.
    session.send_line("Write-Output AFTER-ENTER");
    let second: SlowProcesses = wait_for_next_worker_tree(&pids_path, first.worker, 2);
    wait_for_processes_ended("the first worker tree after Enter", first);
    assert!(
        process_is_alive(second.worker)
            && process_is_alive(second.helper)
            && process_is_alive(second.grandchild),
        "the next prompt's worker tree is alive after Enter"
    );
    let after_command: ScreenSnapshot =
        session.wait_for_screen("command output AFTER-ENTER", WAIT_LIMIT, |screen| {
            return screen.text().contains("AFTER-ENTER");
        });
    assert!(
        after_command.text().contains("AFTER-ENTER"),
        "the command ran and printed its output; screen:\n{}",
        after_command.text()
    );
    // Exiting the shell ends the next prompt's worker tree too.
    let _output: Vec<u8> = session.finish();
    wait_for_processes_ended("the next worker tree after the shell exits", second);
}

/// An empty Enter ends the previous prompt's worker and no process of that tree is left.
#[test]
fn an_empty_enter_ends_the_previous_prompts_worker() {
    // `scratch` owns this test's disposable home, folders and environment.
    let scratch: WindowsPwshScratch = WindowsPwshScratch::new("windows-empty-enter-ends-worker");
    scratch.write_configuration(&keep_only_configuration(&test_executable()));
    // `pids_path` is the marker where each prompt's stay-alive helper appends its worker tree.
    let pids_path: PathBuf = scratch.slow_pids();
    // `session` is the live PowerShell with the hook loaded.
    let mut session: ScreenSession = scratch.start_shell(400);
    wait_for_hooked_prompt(&mut session);
    let first: SlowProcesses = wait_for_slow_processes(&pids_path, 1)[0];
    assert!(
        process_is_alive(first.worker)
            && process_is_alive(first.helper)
            && process_is_alive(first.grandchild),
        "the first worker tree is alive before the empty Enter"
    );
    // Press Enter on an empty line; the new prompt must start its own worker after the old one ends.
    session.send_line("");
    let second: SlowProcesses = wait_for_next_worker_tree(&pids_path, first.worker, 2);
    wait_for_processes_ended("the first worker tree after the empty Enter", first);
    assert!(
        process_is_alive(second.worker)
            && process_is_alive(second.helper)
            && process_is_alive(second.grandchild),
        "the new prompt's worker tree is alive after the empty Enter"
    );
    // Exiting the shell ends the new prompt's worker tree as well.
    let _output: Vec<u8> = session.finish();
    wait_for_processes_ended("the new worker tree after the shell exits", second);
}

/// The shell's exit ends its prompt's worker and every process of that worker tree.
#[test]
fn shell_exit_ends_the_worker_and_its_descendants() {
    // `scratch` owns this test's disposable home, folders and environment.
    let scratch: WindowsPwshScratch = WindowsPwshScratch::new("windows-shell-exit-ends-worker");
    scratch.write_configuration(&keep_only_configuration(&test_executable()));
    // `pids_path` is the marker where the prompt's stay-alive helper appends its worker tree.
    let pids_path: PathBuf = scratch.slow_pids();
    // `session` is the live PowerShell with the hook loaded.
    let mut session: ScreenSession = scratch.start_shell(400);
    wait_for_hooked_prompt(&mut session);
    let processes: SlowProcesses = wait_for_slow_processes(&pids_path, 1)[0];
    assert!(
        process_is_alive(processes.worker)
            && process_is_alive(processes.helper)
            && process_is_alive(processes.grandchild),
        "the worker tree is alive before the shell exits"
    );
    // Ending PowerShell from outside closes its handles without an Enter handler running.
    let _output: Vec<u8> = session.end_shell_process();
    wait_for_processes_ended("the worker tree after the shell exits", processes);
    assert_eq!(
        slow_processes(&pids_path).len(),
        1,
        "no new prompt may start a worker while the shell exits"
    );
}

/// A command of several lines keeps its worker until the complete line is accepted.
#[test]
fn a_line_of_several_rows_keeps_the_worker_until_it_is_accepted() {
    // `scratch` owns this test's disposable home, folders and environment.
    let mut scratch: WindowsPwshScratch = WindowsPwshScratch::new("windows-multiline-keeps-worker");
    // `test_executable` is this test binary run as the two configured slow helpers.
    let test_executable: PathBuf = test_executable();
    scratch.write_configuration(&result_and_keep_configuration(&test_executable));
    // `result_text` is the exact value the triggered helper prints.
    let result_text: &str = "MULTILINE-RESULT";
    scratch.set_variable(SLOW_VALUE_VARIABLE, result_text);
    // `started`, `trigger` and `pids_path` are the marker files the helpers use.
    let started: PathBuf = scratch.result_started();
    let trigger: PathBuf = scratch.result_trigger();
    let pids_path: PathBuf = scratch.slow_pids();
    // `session` is the live PowerShell with the hook loaded on a wide terminal.
    let mut session: ScreenSession = scratch.start_shell(400);
    wait_for_hooked_prompt(&mut session);
    wait_for_file("result slow segment started", &started);
    let first: SlowProcesses = wait_for_slow_processes(&pids_path, 1)[0];
    assert!(
        process_is_alive(first.worker)
            && process_is_alive(first.helper)
            && process_is_alive(first.grandchild),
        "the first worker tree is alive before the incomplete line"
    );
    let before_typing: ScreenSnapshot = session.snapshot();
    let first_prompt_row: usize = prompt_row(&before_typing).expect("the first prompt row exists");
    // Start a command that PowerShell parses as incomplete after the first Enter.
    session.send("if ($true) {\r");
    session.wait_for_screen(
        "continuation row after the first Enter",
        WAIT_LIMIT,
        |screen| {
            // `continued` asks whether the cursor moved below the prompt row for the next line.
            let continued: bool = screen.cursor_row > first_prompt_row;
            // `shows_line` asks whether the typed line is still visible.
            let shows_line: bool = screen.text().contains("if ($true) {");
            return continued && shows_line;
        },
    );
    // The incomplete first Enter must leave the first worker tree running.
    assert_eq!(
        slow_processes(&pids_path).len(),
        1,
        "no new prompt started at the first Enter of the multiline command"
    );
    assert!(
        process_is_alive(first.worker)
            && process_is_alive(first.helper)
            && process_is_alive(first.grandchild),
        "the first worker tree stays alive while the command is incomplete"
    );
    // Trigger a result while the continuation line waits; the worker must still paint it.
    scratch.write_file(&trigger, "go");
    session.wait_for_screen(
        "result painted during the continuation",
        WAIT_LIMIT,
        |screen| {
            // `shown` asks whether the result text reached the screen.
            let shown: bool = screen.text().contains(result_text);
            // `still_one_worker` asks whether no new prompt started yet.
            let still_one_worker: bool = slow_processes(&pids_path).len() == 1;
            return shown && still_one_worker;
        },
    );
    assert!(
        process_is_alive(first.worker),
        "the worker stays alive after painting a result during the continuation"
    );
    // Add another line of the command; Enter is still incomplete because the brace is open.
    session.send("Write-Output MULTILINE-DONE\r");
    session.wait_for_screen("second continuation line", WAIT_LIMIT, |screen| {
        return screen.text().contains("Write-Output MULTILINE-DONE");
    });
    assert_eq!(
        slow_processes(&pids_path).len(),
        1,
        "the worker stays on the same prompt until the line is accepted"
    );
    assert!(
        process_is_alive(first.worker),
        "the worker still runs while the multiline command is incomplete"
    );
    // Close the block and accept the complete command.
    session.send("}\r");
    let second: SlowProcesses = wait_for_next_worker_tree(&pids_path, first.worker, 2);
    let after_command: ScreenSnapshot = session.wait_for_screen(
        "multiline command output and new prompt",
        WAIT_LIMIT,
        |screen| return screen.text().contains("MULTILINE-DONE"),
    );
    assert!(
        after_command.text().contains("MULTILINE-DONE"),
        "the accepted multiline command ran and printed its output; screen:\n{}",
        after_command.text()
    );
    wait_for_processes_ended(
        "the first worker tree after the multiline command is accepted",
        first,
    );
    assert!(
        process_is_alive(second.worker)
            && process_is_alive(second.helper)
            && process_is_alive(second.grandchild),
        "the next prompt's worker tree is alive after accepting the multiline command"
    );
    // Exiting the shell ends the next prompt's worker tree too.
    let _output: Vec<u8> = session.finish();
    wait_for_processes_ended("the next worker tree after the shell exits", second);
}
