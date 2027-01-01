#![cfg(unix)]

//! What:
//! Checks what a person sees on the screen of a real interactive PowerShell on Linux with the async-prompt hook:
//! segments land in their places as their results arrive,
//! the prompt row and typed text stay intact meanwhile,
//! no row changes after a command starts,
//! hostile text in a segment value shows as visible names and never acts,
//! and a failed Google Cloud account rewrite shows stars of the same length
//! with its notice naming the configuration file and segment.
//! Why:
//! The accepted design names these promises for the screen tests,
//! and only real shell bytes read through an `alacritty_terminal` terminal show them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/screen-tests-in-pwsh.test.ts
//! ```

use monochromatic_empty_home as _;

mod first_prompt_keeps_known_rows_fixtures;
mod screen_reading_fixtures;
mod wrapping_and_inserting_rows_fixtures;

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

/// Import the shared wrapping and row-insertion test helpers.
/// What:
/// `OVERFLOW_RESULT` and `WRAPPING_SCREEN_WIDTH` are the shared test value and window width,
/// `overflow_configuration` and `wide_result_configuration` build the two configurations,
/// `find_prompt_row` and `wait_for_prompt_ready` read the prompt row,
/// `prompt_on_bottom_row` moves the prompt to the bottom,
/// and `assert_result_shown_without_cut` checks every character shows with no `…`.
/// Why:
/// The bash and PowerShell screen tests share these pieces for the same late-result behaviour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OVERFLOW_RESULT, WRAPPING_SCREEN_WIDTH, overflowConfiguration, wideResultConfiguration, findPromptRow, waitForPromptReady, promptOnBottomRow, assertResultShownWithoutCut } from './wrapping_and_inserting_rows_fixtures/mod.ts';
/// ```
use crate::wrapping_and_inserting_rows_fixtures::{
    OVERFLOW_RESULT,
    WRAPPING_SCREEN_WIDTH,
    assert_result_shown_without_cut,
    find_prompt_row,
    overflow_configuration,
    prompt_on_bottom_row,
    wait_for_prompt_ready,
    wide_result_configuration,
};

/// Import the file functions.
/// What:
/// `fs` removes a trigger file and checks that a command substitution did not create its marker.
/// Why:
/// The command-start test removes the old trigger before the next prompt,
/// and the hostile-text test proves hostile text never ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { existsSync, rmSync } from 'node:fs';
/// ```
use std::fs;

/// Import the borrowed and owned path types.
/// What:
/// `Path` is a borrowed file path;
/// its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Tests hold marker and trigger paths and pass borrowed paths to fixture helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the time span type.
/// What:
/// `Duration` is a time span used as the deadline of each screen wait.
/// Why:
/// Every wait in these tests has a deadline so nothing waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout uses milliseconds.
/// ```
use std::time::Duration;

/// Import the fixture helpers and shell choice.
/// What:
/// `ScreenReadingScratch` makes disposable folders and a real shell session;
/// `ScreenSession` sends keys and reads the emulated screen;
/// `ScreenSnapshot` holds one screen's rows and cursor;
/// `ShellOnScreen` names the shell;
/// `slow_segment_run_json` builds a slow segment's command array;
/// the rest name the fixture's prompts and folders.
/// Why:
/// Every test uses disposable homes,
/// folders and a real terminal screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenReadingScratch, ScreenSession, ScreenSnapshot, ShellOnScreen, INITIAL_PROMPT_MARKER, WAITING_COMMAND_PROGRAM, WORK_FOLDER_NAME, slow_segment_run_json } from './screen_reading_fixtures/mod.ts';
/// ```
use crate::screen_reading_fixtures::{
    ScreenReadingScratch,
    ScreenSession,
    ScreenSnapshot,
    ShellOnScreen,
    WAITING_COMMAND_PROGRAM,
    WORK_FOLDER_NAME,
    quote_pwsh_path,
    slow_segment_run_json,
};

/// Import the shared first-prompt assertion.
/// What:
/// `wait_for_first_prompt_with_typing` types the test line and checks the folder and character rows.
/// Why:
/// The first prompt of a new shell and after changing folder must show both known rows with typing on the character row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForFirstPromptWithTyping } from './first_prompt_keeps_known_rows_fixtures/mod.ts';
/// ```
use crate::first_prompt_keeps_known_rows_fixtures::wait_for_first_prompt_with_typing;

/// What:
/// The limit on every screen and shell wait in these tests.
/// `Duration` is a time span.
/// Why:
/// PowerShell startup and rendering take longer than bash's,
/// and a stuck shell or missing result must still fail with its screen instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_LIMIT = A_HANG;
/// ```
const WAIT_LIMIT: Duration = A_HANG;

/// What:
/// Starts real interactive PowerShell in the fixture's working folder through its profile,
/// which sources the generated async-prompt hook,
/// and waits for the first hooked prompt.
/// `scratch` is borrowed;
/// `columns` is the pty width;
/// the returned `ScreenSession` owns the shell.
/// Why:
/// Every screen test begins with the same hook load and first hooked prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPwshWithHook(scratch: ScreenReadingScratch, columns: number): ScreenSession
/// ```
fn start_pwsh_with_hook(
    scratch: &ScreenReadingScratch,
    columns: u16,
) -> ScreenSession {
    // `ShellOnScreen::Pwsh` is the shell this test file covers.
    let shell: ShellOnScreen = ShellOnScreen::Pwsh;
    // `scratch.start_shell(shell, columns)` writes the profile sourcing the hook and starts pwsh.
    let mut session: ScreenSession = scratch.start_shell(shell, columns);
    // The first hooked prompt shows the fixture working folder's name.
    session.wait_for_screen("first hook prompt", WAIT_LIMIT, |screen| {
        return screen
            .rows
            .iter()
            .any(|row| return row.contains(WORK_FOLDER_NAME));
    });
    return session;
}

/// What:
/// Switches slow segments on and asks PowerShell for the next prompt below the current one.
/// `session` is borrowed mutably;
/// `scratch` is borrowed.
/// Why:
/// The first prompt already shows both configured rows;
/// an empty Enter starts a fresh worker with the slow segments switched on,
/// and waiting below the earlier prompt row avoids matching that older prompt on the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function getTwoRowPrompt(session: ScreenSession, scratch: ScreenReadingScratch): void
/// ```
fn get_two_row_prompt(
    session: &mut ScreenSession,
    scratch: &ScreenReadingScratch,
) {
    // Wait for the complete first prompt frame before finding the row the next prompt must follow.
    let before_screen: ScreenSnapshot = session.wait_for_screen(
        "complete first prompt before empty Enter",
        WAIT_LIMIT,
        |screen| {
            // `prompt_row` is the lowest row holding PowerShell's prompt markers, the current prompt.
            let prompt_row: Option<usize> = screen
                .rows
                .iter()
                .rposition(|row| return row.contains("pw") && row.contains('❯'));
            // `folder_above` asks whether the row directly above it holds the fixture folder.
            let folder_above: bool = prompt_row
                .and_then(|index| return index.checked_sub(1))
                .and_then(|index| return screen.rows.get(index))
                .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
            // `cursor_on_prompt` asks whether PowerShell placed the cursor on that prompt row.
            let cursor_on_prompt: bool = prompt_row == Some(screen.cursor_row);
            return folder_above && cursor_on_prompt;
        },
    );
    // `before_prompt_row` is the current prompt row before the empty Enter draws the next one.
    let before_prompt_row: usize = pwsh_prompt_row(&before_screen);
    // The marker switches slow segments on in the working folder.
    scratch.write_file(&scratch.work().join("slow-marker"), "");
    // An empty Enter ends the first prompt's worker and draws the next prompt.
    session.send_line("");
    // The next prompt lies below the old prompt row, with its folder row directly above it.
    session.wait_for_screen("two-row hook prompt", WAIT_LIMIT, |screen| {
        // `prompt_row` is the lowest row holding PowerShell's prompt markers, the current prompt.
        let prompt_row: Option<usize> = screen
            .rows
            .iter()
            .rposition(|row| return row.contains("pw") && row.contains('❯'));
        // `new_prompt` asks whether that current prompt lies below the prompt before the empty Enter.
        let new_prompt: bool = prompt_row.is_some_and(|index| return index > before_prompt_row);
        // `folder_above` asks whether the row directly above it holds the fixture folder.
        let folder_above: bool = prompt_row
            .and_then(|index| return index.checked_sub(1))
            .and_then(|index| return screen.rows.get(index))
            .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
        // `cursor_on_prompt` asks whether PowerShell placed the cursor on that prompt row.
        let cursor_on_prompt: bool = prompt_row == Some(screen.cursor_row);
        return new_prompt && folder_above && cursor_on_prompt;
    });
}

/// What:
/// Finds the lowest row holding PowerShell's prompt marker and prompt character,
/// the current prompt.
/// `snapshot` is borrowed;
/// `usize` is its zero-based row index.
/// Why:
/// Older prompt rows stay on the screen,
/// and painting a result must keep the current row and typed text unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pwshPromptRow(snapshot: ScreenSnapshot): number {
///   return snapshot.rows.findIndex((row) => row.includes('pw') && row.includes('❯'));
/// }
/// ```
fn pwsh_prompt_row(snapshot: &ScreenSnapshot) -> usize {
    let found: Option<usize> = snapshot
        .rows
        .iter()
        .rposition(|row| return row.contains("pw") && row.contains('❯'));
    // `match` takes the prompt row index or reports the whole screen.
    match found {
        Some(index) => return index,
        None => panic!(
            "no screen row holds the PowerShell prompt; screen:\n{}",
            snapshot.text()
        ),
    }
}

/// A slow result appears in its segment's place as each result arrives,
/// while the prompt row stays intact.
#[test]
fn segments_land_in_their_places_as_their_results_arrive() {
    // `scratch` owns this test's disposable home, folders and repository.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-segments-arrive");
    // `scratch.repository_in(scratch.work())` makes the working folder a real Git repository.
    let _repository: PathBuf = scratch.repository_in(scratch.work());
    // `started_second`, `trigger_second` and `started_first`, `trigger_first` control the two slow results.
    let started_second: PathBuf = scratch.root().join("second-started");
    let trigger_second: PathBuf = scratch.root().join("second-trigger");
    let started_first: PathBuf = scratch.root().join("first-started");
    let trigger_first: PathBuf = scratch.root().join("first-trigger");
    // `run_second` and `run_first` are the JSON command arrays for the two slow segments.
    let run_second: String = slow_segment_run_json(&started_second, &trigger_second, "SEG-SECOND");
    let run_first: String = slow_segment_run_json(&started_first, &trigger_first, "SEG-FIRST");
    // `config` draws the folder, branch and both slow segments above the prompt row.
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "git-branch", "first", "second"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "first": {{"when-folder-has": ["slow-marker"], "run": {run_first}}},
    "second": {{"when-folder-has": ["slow-marker"], "run": {run_second}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    // `session` is the live PowerShell with the hook loaded, on a wide terminal for one-row segments.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 160);
    get_two_row_prompt(&mut session, &scratch);
    // Both slow stand-ins are running before either result is triggered.
    session.wait_for_file("second slow segment started", &started_second, WAIT_LIMIT);
    session.wait_for_file("first slow segment started", &started_first, WAIT_LIMIT);
    // `before_trigger` is the screen before either result arrives.
    let before_trigger: ScreenSnapshot = session.snapshot();
    let prompt_row: usize = pwsh_prompt_row(&before_trigger);
    let folder_row: usize = prompt_row - 1;
    assert!(
        before_trigger.rows[folder_row].contains(WORK_FOLDER_NAME),
        "the segment row sits directly above the prompt row; screen:\n{}",
        before_trigger.text()
    );
    // `prompt_text_before` is the prompt row text before any result arrives.
    let prompt_text_before: String = before_trigger.rows[prompt_row].clone();
    assert!(
        before_trigger.rows[folder_row].contains("main"),
        "the segment row holds the branch: {:?}",
        before_trigger.rows[folder_row]
    );
    assert!(
        prompt_text_before.contains("pw") && prompt_text_before.contains('❯'),
        "the prompt row holds the shell marker and character: {prompt_text_before:?}"
    );
    // Trigger the second segment first; its result arrives while the first segment has no value.
    scratch.write_file(&trigger_second, "go");
    // `after_second` waits until the folder row holds the second result and the prompt row is redrawn.
    let after_second: ScreenSnapshot =
        session.wait_for_screen("second result on the prompt row", WAIT_LIMIT, |screen| {
            // `prompt_row_is_current` asks whether PowerShell's prompt row stayed on its row.
            let prompt_row_is_current: bool = screen
                .rows
                .iter()
                .rposition(|row| return row.contains("pw") && row.contains('❯'))
                == Some(prompt_row);
            // `prompt_text_matches` asks whether the prompt row again holds its pre-result text.
            let prompt_text_matches: bool = screen
                .rows
                .get(prompt_row)
                .is_some_and(|row| return row == &prompt_text_before);
            // `folder_matches` asks whether the segment row shows only the second result.
            let folder_matches: bool = screen.rows.get(folder_row).is_some_and(|row| {
                return row.contains(WORK_FOLDER_NAME)
                    && row.contains("SEG-SECOND")
                    && !row.contains("SEG-FIRST");
            });
            return prompt_row_is_current && prompt_text_matches && folder_matches;
        });
    // The second result lands on the segment row, leaving the prompt row unchanged.
    assert_eq!(
        pwsh_prompt_row(&after_second),
        prompt_row,
        "there must be one prompt row in its place; screen:\n{}",
        after_second.text()
    );
    assert!(
        after_second.rows[folder_row].contains(WORK_FOLDER_NAME)
            && after_second.rows[folder_row].contains("SEG-SECOND"),
        "the second result must be on the folder's row: {:?}",
        after_second.rows[folder_row]
    );
    assert!(
        !after_second.rows[folder_row].contains("SEG-FIRST"),
        "the first segment has not arrived yet: {:?}",
        after_second.rows[folder_row]
    );
    assert_eq!(
        after_second.rows[prompt_row],
        prompt_text_before,
        "the prompt row must stay intact when the second result arrives; screen:\n{}",
        after_second.text()
    );
    // Trigger the first segment; the row now holds both results in configured order.
    scratch.write_file(&trigger_first, "go");
    // `after_first` waits until the folder row holds both results and the prompt row is redrawn.
    let after_first: ScreenSnapshot = session.wait_for_screen(
        "first and second results on the prompt row",
        WAIT_LIMIT,
        |screen| {
            // `prompt_row_is_current` asks whether PowerShell's prompt row stayed on its row.
            let prompt_row_is_current: bool = screen
                .rows
                .iter()
                .rposition(|row| return row.contains("pw") && row.contains('❯'))
                == Some(prompt_row);
            // `prompt_text_matches` asks whether the prompt row again holds its pre-result text.
            let prompt_text_matches: bool = screen
                .rows
                .get(prompt_row)
                .is_some_and(|row| return row == &prompt_text_before);
            // `folder_matches` asks whether the segment row shows both results in configured order.
            let folder_matches: bool = screen.rows.get(folder_row).is_some_and(|row| {
                return row.contains(WORK_FOLDER_NAME)
                    && row.find("SEG-FIRST").is_some_and(|first| {
                        return row
                            .find("SEG-SECOND")
                            .is_some_and(|second| return first < second);
                    });
            });
            return prompt_row_is_current && prompt_text_matches && folder_matches;
        },
    );
    assert_eq!(
        pwsh_prompt_row(&after_first),
        prompt_row,
        "there must be one prompt row in its place; screen:\n{}",
        after_first.text()
    );
    let row_text: &str = &after_first.rows[folder_row];
    // `first_position` and `second_position` are the two segments' columns in the row text.
    let first_position: usize = row_text
        .find("SEG-FIRST")
        .expect("the first result is visible");
    let second_position: usize = row_text
        .find("SEG-SECOND")
        .expect("the second result is visible");
    assert!(
        first_position < second_position,
        "the first segment must sit before the second: {row_text:?}"
    );
    assert_eq!(
        after_first.rows[prompt_row],
        prompt_text_before,
        "the prompt row must stay intact when the first result arrives; screen:\n{}",
        after_first.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// A slow result paints the reserved row while the prompt row and typed text stay intact and the cursor returns.
#[test]
fn prompt_row_and_typed_text_stay_intact_while_results_arrive() {
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-typed-text-intact");
    // `started` and `trigger` control the one slow segment's result.
    let started: PathBuf = scratch.root().join("slow-started");
    let trigger: PathBuf = scratch.root().join("slow-trigger");
    // `run` is the JSON command array for the slow segment.
    let run: String = slow_segment_run_json(&started, &trigger, "ARRIVED");
    // `config` draws the slow segment above the prompt row.
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "slow"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {{"when-folder-has": ["slow-marker"], "run": {run}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    // `session` is the live PowerShell with the hook loaded.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 120);
    get_two_row_prompt(&mut session, &scratch);
    session.wait_for_file("slow segment started", &started, WAIT_LIMIT);
    // Type a line without Enter so PSReadLine holds typed text on the prompt row.
    session.send("echo kept");
    // `typed_screen` is the screen after PowerShell echoed the typed text and placed the cursor after it.
    let typed_screen: ScreenSnapshot =
        session.wait_for_screen("typed text on the prompt row", WAIT_LIMIT, |screen| {
            return screen.rows.iter().enumerate().any(|(index, row)| {
                // `row_matches` asks whether this row is the prompt row holding the typed text.
                let row_matches: bool =
                    row.contains("pw") && row.contains('❯') && row.contains("echo kept");
                // `cursor_matches` asks whether PowerShell placed the cursor at the typed text's end.
                let cursor_matches: bool =
                    screen.cursor_row == index && screen.cursor_column == row.chars().count();
                return row_matches && cursor_matches;
            });
        });
    let prompt_row: usize = pwsh_prompt_row(&typed_screen);
    assert!(
        typed_screen.rows[prompt_row].contains("echo kept"),
        "the typed text must be on the prompt row: {:?}",
        typed_screen.rows[prompt_row]
    );
    assert_eq!(
        typed_screen.cursor_row, prompt_row,
        "the cursor must stay on the prompt row"
    );
    assert_eq!(
        typed_screen.cursor_column,
        typed_screen.rows[prompt_row].chars().count(),
        "the cursor must sit after the typed text: {:?}",
        typed_screen.rows[prompt_row]
    );
    // `typed_prompt_text`, `typed_cursor` and `folder_row` are the state the result must preserve.
    let typed_prompt_text: String = typed_screen.rows[prompt_row].clone();
    let typed_cursor: (usize, usize) = (typed_screen.cursor_row, typed_screen.cursor_column);
    let folder_row: usize = prompt_row - 1;
    // Trigger the slow result while the typed text waits.
    scratch.write_file(&trigger, "go");
    // `after_result` waits until the result is shown and the whole prompt row is redrawn.
    let after_result: ScreenSnapshot =
        session.wait_for_screen("slow result above typed text", WAIT_LIMIT, |screen| {
            // `prompt_row_is_current` asks whether PowerShell's prompt row stayed on its row.
            let prompt_row_is_current: bool = screen
                .rows
                .iter()
                .rposition(|row| return row.contains("pw") && row.contains('❯'))
                == Some(prompt_row);
            // `prompt_text_matches` asks whether the prompt row again holds the typed text.
            let prompt_text_matches: bool = screen
                .rows
                .get(prompt_row)
                .is_some_and(|row| return row == &typed_prompt_text);
            // `cursor_matches` asks whether PowerShell returned the cursor to the typed text's end.
            let cursor_matches: bool = (screen.cursor_row, screen.cursor_column) == typed_cursor;
            // `result_on_segment_row` asks whether the segment row shows the fresh result.
            let result_on_segment_row: bool = screen.rows.get(folder_row).is_some_and(|row| {
                return row.contains(WORK_FOLDER_NAME) && row.contains("ARRIVED");
            });
            return prompt_row_is_current
                && prompt_text_matches
                && cursor_matches
                && result_on_segment_row;
        });
    assert_eq!(
        pwsh_prompt_row(&after_result),
        prompt_row,
        "there must be one prompt row in its place; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        after_result.rows[prompt_row],
        typed_prompt_text,
        "the prompt row and typed text must stay intact; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        (after_result.cursor_row, after_result.cursor_column),
        typed_cursor,
        "the cursor must return to the typed text's end"
    );
    assert!(
        after_result.rows[folder_row].contains(WORK_FOLDER_NAME)
            && after_result.rows[folder_row].contains("ARRIVED"),
        "the result must land on the segment row: {:?}",
        after_result.rows[folder_row]
    );
    let _output: Vec<u8> = session.finish();
}

/// After a command starts,
/// a late slow result paints no row and leaves the screen unchanged.
#[test]
fn no_row_changes_after_a_command_starts() {
    // `scratch` owns this test's disposable home, folders and environment.
    let mut scratch: ScreenReadingScratch =
        ScreenReadingScratch::new("pwsh-no-paint-after-command");
    // The waiting command reads its started and release marker paths from the fixture environment.
    let command_started: PathBuf = scratch.root().join("command-started");
    let command_release: PathBuf = scratch.root().join("command-release");
    scratch.set_variable(
        "SCREEN_TEST_COMMAND_STARTED",
        command_started.to_str().expect("started path is UTF-8"),
    );
    scratch.set_variable(
        "SCREEN_TEST_COMMAND_RELEASE",
        command_release.to_str().expect("release path is UTF-8"),
    );
    // `started` and `trigger` control the slow segment's result.
    let started: PathBuf = scratch.root().join("slow-started");
    let trigger: PathBuf = scratch.root().join("slow-trigger");
    let run: String = slow_segment_run_json(&started, &trigger, "SEG-LATE");
    // `config` draws the slow segment above the prompt row.
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "slow"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {{"when-folder-has": ["slow-marker"], "run": {run}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    // `session` is the live PowerShell with the hook loaded.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 120);
    get_two_row_prompt(&mut session, &scratch);
    session.wait_for_file("slow segment started", &started, WAIT_LIMIT);
    // `prompt_row_before` is the prompt row's index before the command is typed.
    let before_command: ScreenSnapshot = session.snapshot();
    let prompt_row_before: usize = pwsh_prompt_row(&before_command);
    // Type a short command that prints nothing and waits for the release file.
    session.send_line(WAITING_COMMAND_PROGRAM);
    session.wait_for_file("waiting command started", &command_started, WAIT_LIMIT);
    // `command_running` is the screen while the command is held with no output.
    let command_running: ScreenSnapshot =
        session.wait_for_screen("waiting command running", WAIT_LIMIT, |screen| {
            // `command_row_matches` asks whether the prompt row shows the typed command.
            let command_row_matches: bool = screen
                .rows
                .get(prompt_row_before)
                .is_some_and(|row| return row.contains(WAITING_COMMAND_PROGRAM));
            // `cursor_after_enter` asks whether PowerShell moved the cursor to the next row's first column.
            let cursor_after_enter: bool =
                screen.cursor_row == prompt_row_before + 1 && screen.cursor_column == 0;
            return command_row_matches && cursor_after_enter;
        });
    // Trigger the dead worker's slow result while the command runs.
    scratch.write_file(&trigger, "go");
    session.collect_for(Duration::from_millis(250));
    // `after_late_result` is the screen after the old worker had its chance to paint.
    let after_late_result: ScreenSnapshot = session.snapshot();
    assert_eq!(
        after_late_result.rows,
        command_running.rows,
        "no row may change after the command started; screen:\n{}",
        after_late_result.text()
    );
    assert_eq!(
        (
            after_late_result.cursor_row,
            after_late_result.cursor_column
        ),
        (command_running.cursor_row, command_running.cursor_column),
        "the cursor must not move while the command runs"
    );
    assert!(
        !after_late_result.text().contains("SEG-LATE"),
        "the late result must not reach the screen: {}",
        after_late_result.text()
    );
    // Remove the trigger so the next prompt's worker waits instead of consuming the old one.
    fs::remove_file(&trigger).expect("remove the old trigger file");
    // Release the waiting command so PowerShell returns to a new prompt.
    scratch.write_file(&command_release, "go");
    // `after_command` waits for the next prompt's complete frame below the old prompt row.
    let after_command: ScreenSnapshot =
        session.wait_for_screen("prompt after waiting command", WAIT_LIMIT, |screen| {
            // `prompt_row` is the lowest row holding PowerShell's prompt markers, the current prompt.
            let prompt_row: Option<usize> = screen
                .rows
                .iter()
                .rposition(|row| return row.contains("pw") && row.contains('❯'));
            // `prompt_below_old` asks whether that prompt lies below the old prompt row.
            let prompt_below_old: bool =
                prompt_row.is_some_and(|index| return index > prompt_row_before);
            // `folder_above` asks whether the segment row directly above it holds the folder.
            let folder_above: bool = prompt_row
                .and_then(|index| return index.checked_sub(1))
                .and_then(|index| return screen.rows.get(index))
                .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
            // `cursor_on_prompt` asks whether PowerShell placed the cursor on that prompt row.
            let cursor_on_prompt: bool = prompt_row == Some(screen.cursor_row);
            return prompt_below_old && folder_above && cursor_on_prompt;
        });
    assert!(
        !after_command.text().contains("SEG-LATE"),
        "the old worker's result must never appear: {}",
        after_command.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// What:
/// Types a command while a planted delay holds PSConsoleHostReadLine before PSReadLine reads,
/// and checks the command runs once the delay is released.
/// Why:
/// The screen harness's terminal must keep answering the shell's queries while a test waits on files,
/// or typed input after the prompt is drawn can wait forever for an unanswered query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test('a command typed while a delayed readline starts still runs', () => { ... });
/// ```
#[test]
fn a_command_typed_while_a_delayed_readline_starts_still_runs() {
    // `scratch` owns this test's disposable home, folders and environment.
    let mut scratch: ScreenReadingScratch =
        ScreenReadingScratch::new("pwsh-delayed-readline-typed-command");
    // `command_started` and `command_release` hold the waiting command's marker files.
    let command_started: PathBuf = scratch.root().join("command-started");
    let command_release: PathBuf = scratch.root().join("command-release");
    scratch.set_variable(
        "SCREEN_TEST_COMMAND_STARTED",
        command_started.to_str().expect("started path is UTF-8"),
    );
    scratch.set_variable(
        "SCREEN_TEST_COMMAND_RELEASE",
        command_release.to_str().expect("release path is UTF-8"),
    );
    // `delay_armed` switches the planted delay on only for the prompt after the first one.
    let delay_armed: PathBuf = scratch.root().join("delay-armed");
    // `readline_entered` is written when the delayed wrapper starts, after the prompt is drawn.
    let readline_entered: PathBuf = scratch.root().join("readline-entered");
    // `readline_release` lets the wrapper call PSReadLine after the test typed its command.
    let readline_release: PathBuf = scratch.root().join("readline-release");
    // These three literals are the PowerShell-quoted marker paths the planted wrapper reads and writes.
    let delay_armed_literal: String = quote_pwsh_path(&delay_armed);
    let readline_entered_literal: String = quote_pwsh_path(&readline_entered);
    let readline_release_literal: String = quote_pwsh_path(&readline_release);
    // `profile_suffix` wraps PSConsoleHostReadLine after the hook wraps it and waits while armed.
    let profile_suffix: String = format!(
        "\n$global:__screen_test_previous_console_host_readline = (Get-Command PSConsoleHostReadLine).ScriptBlock\nfunction global:PSConsoleHostReadLine {{\n  if (Test-Path -LiteralPath {delay_armed_literal}) {{\n    [System.IO.File]::WriteAllText({readline_entered_literal}, '')\n    while (-not (Test-Path -LiteralPath {readline_release_literal})) {{ Start-Sleep -Milliseconds 10 }}\n  }}\n  & $global:__screen_test_previous_console_host_readline\n}}\n"
    );
    scratch.set_pwsh_profile_suffix(&profile_suffix);
    // `config` draws the folder row above the prompt row with no slow segments.
    let config: &str = r#"{
  "lines": [
    {"start": ["folder"], "end": []},
    {"start": ["shell", "character"], "end": []}
  ]
}"#;
    scratch.write_configuration(config);
    // `session` is the live PowerShell with the hook loaded on a wide terminal.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 120);
    // Wait for the complete first prompt before the empty Enter draws the next prompt.
    let _ready: ScreenSnapshot = wait_for_prompt_ready(&mut session, "pw", WAIT_LIMIT);
    // Arm the planted delay for the next prompt's PSConsoleHostReadLine call.
    scratch.write_file(&delay_armed, "");
    // An empty Enter draws the next prompt, whose ReadLine call is held before reading.
    session.send_line("");
    // Wait with pumped terminal bytes until the delayed wrapper has started.
    let _entered: ScreenSnapshot =
        session.wait_for_screen("planted readline delay entered", WAIT_LIMIT, |_screen| {
            return readline_entered.exists();
        });
    // Type the command while PSReadLine has not started reading yet.
    session.send_line(WAITING_COMMAND_PROGRAM);
    // Let the wrapper call PSReadLine, which sends its cursor-position query before reading.
    scratch.write_file(&readline_release, "go");
    // The waiting command must run once the terminal answers that query.
    session.wait_for_file("waiting command started", &command_started, WAIT_LIMIT);
    // `running` is the screen while the command is held with no output.
    let _running: ScreenSnapshot =
        session.wait_for_screen("typed command running", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.contains(WAITING_COMMAND_PROGRAM));
        });
    // Release the waiting command so the shell returns to a prompt and finishes cleanly.
    scratch.write_file(&command_release, "go");
    let _output: Vec<u8> = session.finish();
}

/// Hostile text in a slow segment value shows as visible names and never runs or clears the screen.
#[test]
fn hostile_text_in_a_segment_value_shows_as_visible_names_and_never_acts() {
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-hostile-segment-value");
    // `marker_name` is a relative file name a command substitution would create in the working folder.
    let marker_name: &str = "hostile-must-not-exist";
    // `hostile_value` holds command substitutions, backquotes, a percent escape, quotes,
    // a newline, a carriage return and an erase-screen escape sequence.
    let hostile_value: String = format!(
        "$(touch {marker_name}) `touch {marker_name}` 100% %F{{red}} it's \"quoted\" one\ntwo\rthree \u{1b}[2J"
    );
    // `started` and `trigger` control the hostile segment's result.
    let started: PathBuf = scratch.root().join("hostile-started");
    let trigger: PathBuf = scratch.root().join("hostile-trigger");
    let run: String = slow_segment_run_json(&started, &trigger, &hostile_value);
    // `config` draws the hostile slow segment above the prompt row.
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "hostile"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "hostile": {{"when-folder-has": ["slow-marker"], "run": {run}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    // `session` is the live PowerShell with the hook loaded on a wide terminal so the value fits one row.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 300);
    get_two_row_prompt(&mut session, &scratch);
    session.wait_for_file("hostile segment started", &started, WAIT_LIMIT);
    // `before_result` is the screen and cursor before the hostile value arrives.
    let before_result: ScreenSnapshot = session.snapshot();
    let prompt_row: usize = pwsh_prompt_row(&before_result);
    let prompt_cursor: (usize, usize) = (before_result.cursor_row, before_result.cursor_column);
    // `folder_row` is the segment row directly above the prompt row.
    let folder_row: usize = prompt_row - 1;
    // `expected_visible` lists each visible name the hostile value must show.
    let expected_visible: Vec<String> = vec![
        format!("$(touch {marker_name})"),
        format!("`touch {marker_name}`"),
        String::from("100% %F{red}"),
        String::from("it's \"quoted\""),
        String::from("^J"),
        String::from("^M"),
        String::from("^[[2J"),
    ];
    // Trigger the hostile value.
    scratch.write_file(&trigger, "go");
    // `after_result` waits for every visible name, the prompt row and the restored cursor.
    let after_result: ScreenSnapshot =
        session.wait_for_screen("hostile value shows visible names", WAIT_LIMIT, |screen| {
            // `shown` is the whole screen text at this snapshot.
            let shown: String = screen.text();
            // `all_visible_names_shown` asks whether every visible name reached the screen.
            let all_visible_names_shown: bool = expected_visible
                .iter()
                .all(|expected| return shown.contains(expected.as_str()));
            // `prompt_is_current` asks whether PowerShell's prompt row stayed on its row.
            let prompt_is_current: bool = screen
                .rows
                .iter()
                .rposition(|row| return row.contains("pw") && row.contains('❯'))
                == Some(prompt_row);
            // `segment_row_matches` asks whether the hostile value landed on the segment row.
            let segment_row_matches: bool = screen.rows.get(folder_row).is_some_and(|row| {
                return row.contains(WORK_FOLDER_NAME) && row.contains("^[[2J");
            });
            // `prompt_intact` asks whether the prompt row still holds PowerShell's markers.
            let prompt_intact: bool = screen.rows.get(prompt_row).is_some_and(|row| {
                return row.contains("pw") && row.contains('❯');
            });
            // `cursor_matches` asks whether the cursor returned to where typing left it.
            let cursor_matches: bool = (screen.cursor_row, screen.cursor_column) == prompt_cursor;
            return all_visible_names_shown
                && prompt_is_current
                && segment_row_matches
                && prompt_intact
                && cursor_matches;
        });
    // The marker file proves no command substitution in the value was ever run.
    assert!(
        !scratch.work().join(marker_name).exists(),
        "a command substitution from the segment value ran"
    );
    // `shown` is the whole screen text after the hostile value arrives.
    let shown: String = after_result.text();
    for expected in &expected_visible {
        assert!(
            shown.contains(expected.as_str()),
            "the screen must show {expected:?}; screen:\n{shown}"
        );
    }
    // The erase-screen sequence became text, so the folder and prompt rows still stand.
    assert!(
        after_result.rows[folder_row].contains(WORK_FOLDER_NAME)
            && after_result.rows[folder_row].contains("^[[2J"),
        "the hostile value must lie on the segment row: {:?}",
        after_result.rows[folder_row]
    );
    assert_eq!(
        pwsh_prompt_row(&after_result),
        prompt_row,
        "the prompt row must stay in place; screen:\n{}",
        after_result.text()
    );
    assert!(
        after_result.rows[prompt_row].contains("pw") && after_result.rows[prompt_row].contains('❯'),
        "the prompt must survive the hostile value: {:?}",
        after_result.rows[prompt_row]
    );
    assert_eq!(
        (after_result.cursor_row, after_result.cursor_column),
        prompt_cursor,
        "the cursor must return to where typing left it"
    );
    let _output: Vec<u8> = session.finish();
}

/// A result that arrives after the window became narrower is laid out for the new width,
/// so the prompt row and the typed text stay as they were.
#[test]
fn a_late_result_is_laid_out_for_the_window_as_it_is_now() {
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-narrower-window");
    let started: PathBuf = scratch.root().join("slow-started");
    let trigger: PathBuf = scratch.root().join("slow-trigger");
    let run: String = slow_segment_run_json(&started, &trigger, "SEG-NARROW");
    // The clock stands at the right edge, so its column shows which width the row was laid out for.
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "slow"], "end": ["clock"]}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {{"when-folder-has": ["slow-marker"], "run": {run}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    let wide: u16 = 120;
    let narrow: u16 = 70;
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, wide);
    get_two_row_prompt(&mut session, &scratch);
    session.wait_for_file("slow segment started", &started, WAIT_LIMIT);
    session.send("echo kept");
    session.wait_for_screen("typed text on the prompt row", WAIT_LIMIT, |screen| {
        return screen.rows[pwsh_prompt_row(screen)].contains("echo kept");
    });
    let rows: u16 = u16::try_from(session.snapshot().rows.len()).expect("the screen's rows fit");
    session.resize(narrow, rows);
    // The shell draws its own row again for the new size before the result comes.
    session.collect_for(Duration::from_millis(500));
    scratch.write_file(&trigger, "go");
    let after: ScreenSnapshot =
        session.wait_for_screen("the result above the prompt row", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.contains("SEG-NARROW"));
        });
    let prompt_row: usize = pwsh_prompt_row(&after);
    assert!(
        after.rows[prompt_row].contains("echo kept"),
        "the typed text must stay; screen:\n{}",
        after.text()
    );
    let segment_row: &str = after.rows[prompt_row - 1].trim_end();
    assert!(
        segment_row.contains("SEG-NARROW"),
        "the result must stand right above the prompt row; screen:\n{}",
        after.text()
    );
    assert_eq!(
        segment_row.chars().count(),
        usize::from(narrow),
        "the clock must end at the new right edge; screen:\n{}",
        after.text()
    );
    // Ctrl+L has PowerShell itself draw the prompt again, which must use the new width too.
    session.send("\u{c}");
    let redrawn: ScreenSnapshot = session.wait_for_screen(
        "the prompt alone after clear screen",
        WAIT_LIMIT,
        |screen| {
            // The prompt before it is gone once only one row holds the prompt character.
            let prompts: usize = screen
                .rows
                .iter()
                .filter(|row| return row.contains('❯'))
                .count();
            return prompts == 1
                && screen.text().contains("SEG-NARROW")
                && screen.text().contains("echo kept");
        },
    );
    let redrawn_segment_row: &str = redrawn.rows[pwsh_prompt_row(&redrawn) - 1].trim_end();
    assert_eq!(
        redrawn_segment_row.chars().count(),
        usize::from(narrow),
        "PowerShell's own redraw must end at the new right edge; screen:\n{}",
        redrawn.text()
    );
    session.send("\u{3}");
    let _output: Vec<u8> = session.finish();
}

/// PowerShell's own prompt redraw after clear screen shows the results so far and keeps the prompt row.
#[test]
fn clear_screen_redraw_shows_results_so_far() {
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-clear-screen");
    // `started` and `trigger` control the slow segment's result.
    let started: PathBuf = scratch.root().join("slow-started");
    let trigger: PathBuf = scratch.root().join("slow-trigger");
    // `run` is the JSON command array for the slow segment.
    let run: String = slow_segment_run_json(&started, &trigger, "CLEARED-RESULT");
    // `config` draws the slow segment above the prompt row.
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "slow"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {{"when-folder-has": ["slow-marker"], "run": {run}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    // `session` is the live PowerShell with the hook loaded.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 120);
    get_two_row_prompt(&mut session, &scratch);
    // `old_prompt_row` is the prompt row before the command adds scrollback to clear.
    let old_prompt: ScreenSnapshot = session.snapshot();
    let old_prompt_row: usize = pwsh_prompt_row(&old_prompt);
    // Run a command whose output row must disappear when clear screen redraws the prompt.
    session.send_line("Write-Output BEFORE-CLEAR");
    session.wait_for_screen(
        "prompt after the scrollback command",
        WAIT_LIMIT,
        |screen| {
            // `prompt_row` is the lowest row holding PowerShell's prompt markers, the current prompt.
            let prompt_row: Option<usize> = screen
                .rows
                .iter()
                .rposition(|row| return row.contains("pw") && row.contains('❯'));
            // `prompt_below_old` asks whether that prompt lies below the old prompt row.
            let prompt_below_old: bool =
                prompt_row.is_some_and(|index| return index > old_prompt_row);
            // `folder_above` asks whether the segment row directly above it holds the folder.
            let folder_above: bool = prompt_row
                .and_then(|index| return index.checked_sub(1))
                .and_then(|index| return screen.rows.get(index))
                .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
            // `cursor_on_prompt` asks whether PowerShell placed the cursor on that prompt row.
            let cursor_on_prompt: bool = prompt_row == Some(screen.cursor_row);
            return prompt_below_old
                && folder_above
                && cursor_on_prompt
                && screen.text().contains("BEFORE-CLEAR");
        },
    );
    session.wait_for_file("slow segment started", &started, WAIT_LIMIT);
    // Trigger the slow result so the current prompt block shows it.
    scratch.write_file(&trigger, "go");
    session.wait_for_screen("slow result before clear screen", WAIT_LIMIT, |screen| {
        // `prompt_row` is the lowest row holding PowerShell's prompt markers, the current prompt.
        let prompt_row: Option<usize> = screen
            .rows
            .iter()
            .rposition(|row| return row.contains("pw") && row.contains('❯'));
        // `segment_row_matches` asks whether the row directly above it holds the fresh result.
        let segment_row_matches: bool = prompt_row
            .and_then(|index| return index.checked_sub(1))
            .and_then(|index| return screen.rows.get(index))
            .is_some_and(|row| {
                return row.contains(WORK_FOLDER_NAME) && row.contains("CLEARED-RESULT");
            });
        // `prompt_intact` asks whether that prompt row still holds PowerShell's markers.
        let prompt_intact: bool = prompt_row.is_some_and(|index| {
            return screen.rows.get(index).is_some_and(|row| {
                return row.contains("pw") && row.contains('❯');
            });
        });
        return segment_row_matches && prompt_intact;
    });
    // Ctrl+L asks PSReadLine to clear the screen and draw the prompt again.
    session.send("\u{c}");
    // `after_clear` waits until the old scrollback row is gone and the redrawn prompt is complete.
    let after_clear: ScreenSnapshot =
        session.wait_for_screen("clear screen redraw with result", WAIT_LIMIT, |screen| {
            // `prompt_row` is the row holding PowerShell's prompt markers.
            let prompt_row: Option<usize> = screen
                .rows
                .iter()
                .rposition(|row| return row.contains("pw") && row.contains('❯'));
            // `segment_row_matches` asks whether the row directly above it holds the fresh result.
            let segment_row_matches: bool = prompt_row
                .and_then(|index| return index.checked_sub(1))
                .and_then(|index| return screen.rows.get(index))
                .is_some_and(|row| {
                    return row.contains(WORK_FOLDER_NAME) && row.contains("CLEARED-RESULT");
                });
            // `prompt_intact` asks whether that prompt row still holds PowerShell's markers.
            let prompt_intact: bool = prompt_row.is_some_and(|index| {
                return screen.rows.get(index).is_some_and(|row| {
                    return row.contains("pw") && row.contains('❯');
                });
            });
            return !screen.text().contains("BEFORE-CLEAR") && segment_row_matches && prompt_intact;
        });
    let prompt_row: usize = pwsh_prompt_row(&after_clear);
    let segment_row: usize = prompt_row - 1;
    assert!(
        after_clear.rows[segment_row].contains(WORK_FOLDER_NAME)
            && after_clear.rows[segment_row].contains("CLEARED-RESULT"),
        "the redrawn prompt must show the result on the segment row: {:?}",
        after_clear.rows[segment_row]
    );
    let _output: Vec<u8> = session.finish();
}

/// A failed Google Cloud account rewrite shows stars of the account's length and a plain notice,
/// never the address or a PowerShell error record.
#[test]
fn a_failed_account_rewrite_shows_stars_of_the_same_length() {
    // `scratch` owns this test's disposable home, folders and environment.
    let mut scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-account-stars");
    // `account` is a made-up address at the reserved example domain.
    let account: &str = "person@example.com";
    // `region` is made-up region text shown beside the masked account.
    let region: &str = "example-region";
    // The broken `rewrite` pattern makes the account mask fail closed to stars.
    let config: String = String::from(
        r#"{
  "lines": [
    {"start": ["folder", "gcloud"], "end": []},
    {"start": ["shell", "character"], "end": []}
  ],
  "segments": {
    "gcloud": {
      "rewrite": {"value": "account", "replace": "(", "with": "*"}
    }
  }
}"#,
    );
    scratch.write_configuration(&config);
    // `scratch.write_gcloud_configuration(...)` writes the active Google Cloud files and sets CLOUDSDK_CONFIG.
    let _gcloud_folder: PathBuf = scratch.write_gcloud_configuration(account, region);
    // `session` is the live PowerShell with the hook loaded on a wide terminal.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 200);
    get_two_row_prompt(&mut session, &scratch);
    // `expected_stars` is one star for each character of the account.
    let expected_stars: String = "*".repeat(account.chars().count());
    // `after_result` waits until the masked account and region reach the redrawn prompt's segment row.
    let after_result: ScreenSnapshot = session.wait_for_screen(
        "masked account and region on the prompt",
        WAIT_LIMIT,
        |screen| {
            // `prompt_row` is the row holding PowerShell's prompt markers.
            let prompt_row: Option<usize> = screen
                .rows
                .iter()
                .rposition(|row| return row.contains("pw") && row.contains('❯'));
            // `old_and_current_prompt_rows` asks whether the earlier prompt row and the current prompt row are both on the screen.
            let old_and_current_prompt_rows: bool = screen
                .rows
                .iter()
                .filter(|row| return row.contains("pw") && row.contains('❯'))
                .count()
                == 2;
            // `prompt_intact` asks whether that prompt row still holds PowerShell's markers.
            let prompt_intact: bool = prompt_row.is_some_and(|index| {
                return screen.rows.get(index).is_some_and(|row| {
                    return row.contains("pw") && row.contains('❯');
                });
            });
            // `segment_row_matches` asks whether the row directly above it holds the stars and region.
            let segment_row_matches: bool = prompt_row
                .and_then(|index| return index.checked_sub(1))
                .and_then(|index| return screen.rows.get(index))
                .is_some_and(|row| {
                    return row.contains(&expected_stars) && row.contains(region);
                });
            // `shown_notice` asks whether the configuration notice is on the screen.
            // The notice names the file by its full path, so its rows are joined first: where the window cuts the path
            // depends on where the checkout is.
            let notice_text: String = screen.text_with_wrapped_rows_joined();
            let shown_notice: bool =
                notice_text.contains("prompt.jsonc") && notice_text.contains("gcloud");
            return old_and_current_prompt_rows
                && prompt_intact
                && segment_row_matches
                && shown_notice;
        },
    );
    // `shown` is the whole screen text with wrapped rows joined, so no name is hidden by the window's edge.
    let shown: String = after_result.text_with_wrapped_rows_joined();
    assert!(
        !shown.contains(account),
        "the raw account must never reach the screen:\n{shown}"
    );
    let prompt_row: usize = pwsh_prompt_row(&after_result);
    assert_eq!(
        after_result
            .rows
            .iter()
            .filter(|row| return row.contains("pw") && row.contains('❯'))
            .count(),
        2,
        "there must be the old prompt row and one current prompt row; screen:\n{}",
        after_result.text()
    );
    let gcloud_row: usize = prompt_row - 1;
    assert!(
        after_result.rows[gcloud_row].contains(&expected_stars),
        "the masked account must be stars of its own length: {:?}",
        after_result.rows[gcloud_row]
    );
    assert!(
        after_result.rows[gcloud_row].contains(region),
        "the region must sit beside the stars: {:?}",
        after_result.rows[gcloud_row]
    );
    assert!(
        shown.contains("prompt.jsonc") && shown.contains("gcloud"),
        "a notice must name the configuration file and the segment:\n{shown}"
    );
    // What:     `String::from_utf8_lossy(session.collected())` decodes the terminal bytes
    //           into text, replacing any invalid UTF-8 with the replacement character.
    //           Its return type is `Cow<str>` (siblings: `String`, owned; `&str`, borrowed),
    //           which borrows the bytes when they are valid UTF-8 or owns a new `String`
    //           when replacement was needed.
    // Why:      A notice printed as a PowerShell error record carries the red bold
    //           escape `ESC [ 31 ; 1 m`, while a plain console error write has none.
    // Gotcha:   `session.collected()` lends the byte list only for this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const collectedText = new TextDecoder('utf-8').decode(session.collected());
    // ```
    let collected_text = String::from_utf8_lossy(session.collected());
    assert!(
        !collected_text.contains("\u{1b}[31;1m"),
        "the notice must not print as a PowerShell error record:\n{collected_text}"
    );
    // Running a command after the notice shows whether PowerShell added it to `$Error`.
    session.send_line("Write-Output ('ERROR_COUNT_' + [string]$Error.Count)");
    // `error_count_screen` waits for the command's output row, not its typed command row.
    let error_count_screen: ScreenSnapshot =
        session.wait_for_screen("error count after the notice", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.trim() == "ERROR_COUNT_0");
        });
    assert!(
        error_count_screen.text().contains("ERROR_COUNT_0"),
        "the notice must not add entries to $Error; screen:\n{}",
        error_count_screen.text()
    );
    assert!(
        after_result.rows[prompt_row].contains("pw") && after_result.rows[prompt_row].contains('❯'),
        "the prompt row must stay intact: {:?}",
        after_result.rows[prompt_row]
    );
    let _output: Vec<u8> = session.finish();
}

/// The first prompt of a new shell in a folder with nothing remembered keeps every known row.
#[test]
fn first_prompt_of_a_new_shell_keeps_every_known_row() {
    // `scratch` owns this test's disposable home, folders and fresh state for a new shell.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-first-prompt-rows");
    // `session` is a new interactive PowerShell whose first prompt is in a folder with nothing remembered.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 200);
    // `first_prompt` is the checked screen after typing `ls` on that first prompt.
    let _first_prompt: ScreenSnapshot =
        wait_for_first_prompt_with_typing(&mut session, "pw", WORK_FOLDER_NAME, WAIT_LIMIT);
    // Ctrl+C cancels the typed line before ending the shell cleanly.
    session.send("\u{3}");
    let _output: Vec<u8> = session.finish();
}

/// The first prompt after changing folder to one with nothing remembered keeps every known row.
#[test]
fn first_prompt_after_cd_keeps_every_known_row() {
    // `scratch` owns this test's disposable home, folders and state.
    let scratch: ScreenReadingScratch =
        ScreenReadingScratch::new("pwsh-after-cd-first-prompt-rows");
    // `session` is a new interactive PowerShell whose first prompt is in the fixture working folder.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 200);
    // `second_folder_name` is a folder this shell has not shown yet, so nothing is remembered for it.
    let second_folder_name: &str = "second-screen-work-folder";
    // `second_folder` is that folder's path under the fixture root.
    let second_folder: PathBuf = scratch.root().join(second_folder_name);
    // `scratch.write_file(...)` makes the folder and one child file so changing folder can enter it.
    scratch.write_file(&second_folder.join("keep"), "");
    // `cd_command` changes into the new folder with the path quoted as one PowerShell string.
    let cd_command: String = format!(
        "Set-Location -LiteralPath {}",
        quote_pwsh_path(&second_folder)
    );
    session.send_line(&cd_command);
    // Wait for the new folder's prompt row, which carries the clock, rather than the typed cd line.
    session.wait_for_screen("first prompt in the second folder", WAIT_LIMIT, |screen| {
        return screen
            .rows
            .iter()
            .any(|row| return row.contains(second_folder_name) && row.contains(":"));
    });
    // `second_prompt` is the checked screen after typing `ls` on the first prompt in that new folder.
    let _second_prompt: ScreenSnapshot =
        wait_for_first_prompt_with_typing(&mut session, "pw", second_folder_name, WAIT_LIMIT);
    // Ctrl+C cancels the typed line before ending the shell cleanly.
    session.send("\u{3}");
    let _output: Vec<u8> = session.finish();
}

/// A late result that overflows the reserved rows inserts rows with the prompt row and typed text intact.
#[test]
fn a_late_result_that_overflows_reserved_rows_inserts_rows_with_prompt_and_typed_text_intact() {
    // `scratch` owns this test's disposable home, folders and environment.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-overflow-rows");
    // `started` and `trigger` control the one slow segment's result.
    let started: PathBuf = scratch.root().join("overflow-started");
    let trigger: PathBuf = scratch.root().join("overflow-trigger");
    // `run` is the JSON command array for the slow segment.
    let run: String = slow_segment_run_json(&started, &trigger, OVERFLOW_RESULT);
    scratch.write_configuration(&overflow_configuration(&run));
    // `session` is the live shell with the hook loaded.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, WRAPPING_SCREEN_WIDTH);
    // `get_two_row_prompt` switches the slow segment on and draws the next hooked prompt.
    get_two_row_prompt(&mut session, &scratch);
    // Wait for the slow segment's stand-in command to start, showing the screen if it does not.
    let _started: ScreenSnapshot =
        session.wait_for_screen("overflow slow segment started", WAIT_LIMIT, |_screen| {
            return started.exists();
        });
    let _ready: ScreenSnapshot = wait_for_prompt_ready(&mut session, "pw", WAIT_LIMIT);
    // Type a line without Enter so the typed text waits on the prompt row.
    session.send("echo kept");
    let typed_screen: ScreenSnapshot =
        session.wait_for_screen("typed text on the prompt row", WAIT_LIMIT, |screen| {
            // `prompt_row` is the current prompt row, if painted.
            let Some(prompt_row) = find_prompt_row(screen, "pw") else {
                return false;
            };
            // `row` borrows the prompt row's text.
            let Some(row) = screen.rows.get(prompt_row) else {
                return false;
            };
            // `cursor_matches` checks the cursor sits after the typed text.
            let cursor_matches: bool =
                screen.cursor_row == prompt_row && screen.cursor_column == row.chars().count();
            return row.contains("echo kept") && cursor_matches;
        });
    let prompt_row_before: usize =
        find_prompt_row(&typed_screen, "pw").expect("typed prompt row is visible");
    let typed_text: String = typed_screen.rows[prompt_row_before].clone();
    let typed_column: usize = typed_screen.cursor_column;
    // Trigger the long slow result while the typed text waits.
    scratch.write_file(&trigger, "go");
    let after_result: ScreenSnapshot =
        session.wait_for_screen("overflow result inserted", WAIT_LIMIT, |screen| {
            // `prompt_row` is the current prompt row, if painted.
            let Some(prompt_row) = find_prompt_row(screen, "pw") else {
                return false;
            };
            // `prompt_text_matches` asks whether the prompt row holds the same typed text.
            let prompt_text_matches: bool = screen
                .rows
                .get(prompt_row)
                .is_some_and(|row| return row == &typed_text);
            // `cursor_matches` asks whether the cursor stayed after the typed text.
            let cursor_matches: bool =
                screen.cursor_row == prompt_row && screen.cursor_column == typed_column;
            // `joined` collects the trimmed screen rows without separators to find the wrapped result.
            let mut joined: String = String::new();
            for row in &screen.rows {
                joined.push_str(row.trim_end());
            }
            let result_shown: bool = joined.contains(OVERFLOW_RESULT);
            return prompt_row > prompt_row_before
                && prompt_text_matches
                && cursor_matches
                && result_shown
                && !screen.text().contains('…');
        });
    let prompt_row_after: usize =
        find_prompt_row(&after_result, "pw").expect("the moved prompt row is visible");
    assert!(
        prompt_row_after > prompt_row_before,
        "the prompt row must move down when rows are inserted; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        after_result.rows[prompt_row_after],
        typed_text,
        "the prompt row and typed text must stay intact; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        (after_result.cursor_row, after_result.cursor_column),
        (prompt_row_after, typed_column),
        "the cursor must follow the prompt row to the end of the typed text"
    );
    assert_result_shown_without_cut(&after_result, OVERFLOW_RESULT);
    let _output: Vec<u8> = session.finish();
}

/// A late result on the bottom prompt row scrolls first and inserts rows with the prompt row intact.
#[test]
fn a_late_result_on_the_bottom_prompt_row_scrolls_and_inserts_rows_intact() {
    // `scratch` owns this test's disposable home, folders and environment.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-bottom-row-insert");
    // `started` and `trigger` control the one slow segment's result.
    let started: PathBuf = scratch.root().join("bottom-started");
    let trigger: PathBuf = scratch.root().join("bottom-trigger");
    // `run` is the JSON command array for the slow segment.
    let run: String = slow_segment_run_json(&started, &trigger, OVERFLOW_RESULT);
    scratch.write_configuration(&overflow_configuration(&run));
    // `session` is the live shell with the hook loaded.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, WRAPPING_SCREEN_WIDTH);
    let _ready: ScreenSnapshot = wait_for_prompt_ready(&mut session, "pw", WAIT_LIMIT);
    // Move the prompt to the screen's bottom row with filler echo commands.
    let bottom_screen: ScreenSnapshot = prompt_on_bottom_row(&mut session, "pw", WAIT_LIMIT);
    let bottom_row: usize = bottom_screen.rows.len() - 1;
    assert_eq!(
        find_prompt_row(&bottom_screen, "pw"),
        Some(bottom_row),
        "the prompt must stand on the bottom row before the result arrives"
    );
    // The marker switches the slow segment on in the working folder.
    scratch.write_file(&scratch.work().join("slow-marker"), "");
    // An empty Enter draws the next prompt at the bottom row and starts the slow segment's worker.
    session.send_line("");
    // Wait for the screen to change to the next prompt at the bottom row, reading what PowerShell draws.
    let _new_prompt: ScreenSnapshot =
        session.wait_for_screen("next prompt at the bottom row", WAIT_LIMIT, |screen| {
            // `screen_changed` asks whether the shell has processed the empty Enter and redrawn.
            let screen_changed: bool = screen.rows != bottom_screen.rows;
            // `prompt_row` is the current prompt row, if painted.
            let Some(prompt_row) = find_prompt_row(screen, "pw") else {
                return false;
            };
            // `folder_above` asks whether the segment row directly above it holds the fixture folder.
            let folder_above: bool = prompt_row
                .checked_sub(1)
                .and_then(|index| return screen.rows.get(index))
                .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
            // `cursor_on_prompt` asks whether PowerShell placed the cursor on that prompt row.
            let cursor_on_prompt: bool = prompt_row == screen.cursor_row;
            return screen_changed && prompt_row == bottom_row && folder_above && cursor_on_prompt;
        });
    session.wait_for_file("bottom slow segment started", &started, WAIT_LIMIT);
    // Type a line without Enter so the typed text waits on the bottom prompt row.
    session.send("echo kept");
    let typed_screen: ScreenSnapshot = session.wait_for_screen(
        "typed text on the bottom prompt row",
        WAIT_LIMIT,
        |screen| {
            // `prompt_row` is the current prompt row, if painted.
            let Some(prompt_row) = find_prompt_row(screen, "pw") else {
                return false;
            };
            // `row` borrows the prompt row's text.
            let Some(row) = screen.rows.get(prompt_row) else {
                return false;
            };
            // `cursor_matches` checks the cursor sits after the typed text on the bottom row.
            let cursor_matches: bool =
                screen.cursor_row == prompt_row && screen.cursor_column == row.chars().count();
            return prompt_row == bottom_row && row.contains("echo kept") && cursor_matches;
        },
    );
    let typed_text: String = typed_screen.rows[bottom_row].clone();
    let typed_column: usize = typed_screen.cursor_column;
    // Trigger the long slow result while the typed text waits on the bottom row.
    scratch.write_file(&trigger, "go");
    let after_result: ScreenSnapshot =
        session.wait_for_screen("bottom row scrolled and inserted", WAIT_LIMIT, |screen| {
            // `prompt_row` is the current prompt row, if painted.
            let Some(prompt_row) = find_prompt_row(screen, "pw") else {
                return false;
            };
            // `prompt_text_matches` asks whether the bottom prompt row holds the same typed text.
            let prompt_text_matches: bool = screen
                .rows
                .get(prompt_row)
                .is_some_and(|row| return row == &typed_text);
            // `cursor_matches` asks whether the cursor stayed after the typed text.
            let cursor_matches: bool =
                screen.cursor_row == prompt_row && screen.cursor_column == typed_column;
            // `joined` collects the trimmed screen rows without separators to find the wrapped result.
            let mut joined: String = String::new();
            for row in &screen.rows {
                joined.push_str(row.trim_end());
            }
            let result_shown: bool = joined.contains(OVERFLOW_RESULT);
            return prompt_row == bottom_row
                && prompt_text_matches
                && cursor_matches
                && result_shown
                && !screen.text().contains('…');
        });
    assert_eq!(
        find_prompt_row(&after_result, "pw"),
        Some(bottom_row),
        "the prompt must stay on the bottom row after the screen scrolls; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        after_result.rows[bottom_row],
        typed_text,
        "the bottom prompt row and typed text must stay intact; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        (after_result.cursor_row, after_result.cursor_column),
        (bottom_row, typed_column),
        "the cursor must return to the typed text on the bottom row"
    );
    assert_result_shown_without_cut(&after_result, OVERFLOW_RESULT);
    let _output: Vec<u8> = session.finish();
}

/// A segment wider than the window wraps across rows without `…` and keeps every value.
#[test]
fn a_segment_wider_than_the_window_wraps_across_rows_without_cutting() {
    // `scratch` owns this test's disposable home, folders and environment.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-wide-segment-wraps");
    // `started` and `trigger` control the one slow segment's result.
    let started: PathBuf = scratch.root().join("wide-started");
    let trigger: PathBuf = scratch.root().join("wide-trigger");
    // `run` is the JSON command array for the slow segment.
    let run: String = slow_segment_run_json(&started, &trigger, OVERFLOW_RESULT);
    scratch.write_configuration(&wide_result_configuration(&run));
    // `session` is the live shell with the hook loaded.
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, WRAPPING_SCREEN_WIDTH);
    let before: ScreenSnapshot = wait_for_prompt_ready(&mut session, "pw", WAIT_LIMIT);
    let before_prompt_row: usize =
        find_prompt_row(&before, "pw").expect("the first prompt row is visible");
    // The marker switches the slow segment on in the working folder.
    scratch.write_file(&scratch.work().join("slow-marker"), "");
    // An empty Enter draws the next prompt, whose worker starts the slow segment.
    session.send_line("");
    // Wait for the next prompt row below the first one, reading the screen PowerShell draws.
    let _new_prompt: ScreenSnapshot =
        session.wait_for_screen("next prompt after empty Enter", WAIT_LIMIT, |screen| {
            // `prompt_row` is the current prompt row, if painted.
            let Some(prompt_row) = find_prompt_row(screen, "pw") else {
                return false;
            };
            return prompt_row > before_prompt_row && screen.cursor_row == prompt_row;
        });
    session.wait_for_file("wide slow segment started", &started, WAIT_LIMIT);
    let _ready: ScreenSnapshot = wait_for_prompt_ready(&mut session, "pw", WAIT_LIMIT);
    // Trigger the wide slow result.
    scratch.write_file(&trigger, "go");
    let after_result: ScreenSnapshot =
        session.wait_for_screen("wide result wrapped over rows", WAIT_LIMIT, |screen| {
            // `prompt_row` is the current prompt row, if painted.
            let Some(prompt_row) = find_prompt_row(screen, "pw") else {
                return false;
            };
            // `prompt_row_matches` asks whether the folder and prompt character stay on the prompt row.
            let prompt_row_matches: bool = screen.rows.get(prompt_row).is_some_and(|row| {
                return row.contains(WORK_FOLDER_NAME) && row.contains("pw") && row.contains('❯');
            });
            // `joined` collects the trimmed screen rows without separators to find the wrapped result.
            let mut joined: String = String::new();
            for row in &screen.rows {
                joined.push_str(row.trim_end());
            }
            return prompt_row_matches
                && joined.contains(OVERFLOW_RESULT)
                && !screen.text().contains('…');
        });
    assert_result_shown_without_cut(&after_result, OVERFLOW_RESULT);
    assert!(
        !after_result
            .rows
            .iter()
            .any(|row| return row.contains(OVERFLOW_RESULT)),
        "a segment wider than the window must span more than one row; screen:\n{}",
        after_result.text()
    );
    let prompt_row: usize =
        find_prompt_row(&after_result, "pw").expect("the prompt row is visible");
    assert!(
        after_result.rows[prompt_row].contains(WORK_FOLDER_NAME)
            && after_result.rows[prompt_row].contains("pw")
            && after_result.rows[prompt_row].contains('❯'),
        "the prompt row must stay intact; screen:\n{}",
        after_result.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// A worker still drawing when Enter leaves its prompt paints nothing afterwards
/// ([issue 7186](https://github.com/Aquaticats/Monochromatic/issues/7186):
/// on a busy machine that paint erased a prompt row).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a prompt left while its rows are drawn is never painted', async () => { /* ... */ });
/// ```
#[test]
fn a_prompt_left_while_its_rows_are_drawn_is_never_painted() {
    // `scratch` owns this test's disposable home, folders and environment.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-left-while-drawing");
    let _repository: PathBuf = scratch.repository_in(scratch.work());
    // `started` and `trigger` control the slow segment's result.
    let started: PathBuf = scratch.root().join("slow-started");
    let trigger: PathBuf = scratch.root().join("slow-trigger");
    let run: String = slow_segment_run_json(&started, &trigger, "SEG-LATE");
    // The branch segment makes every drawing read the branch file the test can hold.
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "git-branch", "slow"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {{"when-folder-has": ["slow-marker"], "run": {run}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 160);
    get_two_row_prompt(&mut session, &scratch);
    session.wait_for_file("slow segment started", &started, WAIT_LIMIT);
    let before_enter: ScreenSnapshot = session.snapshot();
    let left_prompt_row: usize = pwsh_prompt_row(&before_enter);
    // From here on a drawing waits in the middle, until `held_reader` lets it go on.
    let waiting_branch_file = scratch.make_the_branch_file_wait();
    scratch.write_file(&trigger, "go");
    let held_reader = waiting_branch_file.wait_for_a_reader(WAIT_LIMIT);
    // The next prompt's own slow segment must stay without a result, so that nothing else paints.
    fs::remove_file(&trigger).expect("remove the trigger file");
    fs::remove_file(&started).expect("remove the started marker");
    // Enter leaves the prompt while its worker is held.
    session.send_line("");
    session.wait_for_screen("prompt after the empty Enter", WAIT_LIMIT, |screen| {
        return screen
            .rows
            .iter()
            .rposition(|row| return row.contains("pw") && row.contains('❯'))
            .is_some_and(|index| {
                return index > left_prompt_row && index == screen.cursor_row;
            });
    });
    session.wait_for_file(
        "slow segment of the next prompt started",
        &started,
        WAIT_LIMIT,
    );
    let before_release: ScreenSnapshot = session.snapshot();
    let bytes_before_release: usize = session.collected().len();
    held_reader.let_it_go_on();
    session.collect_for(Duration::from_millis(1000));
    // `ESC 7` saves the cursor and is the start of every paint.
    let painted: bool = session.collected()[bytes_before_release..]
        .windows(2)
        .any(|window| return window == b"\x1b7");
    let settled: ScreenSnapshot = session.snapshot();
    assert!(
        !painted,
        "the worker of the prompt left by Enter painted after it; screen:\n{}",
        settled.text()
    );
    assert_eq!(
        settled.rows, before_release.rows,
        "no row may change after Enter left the prompt"
    );
    let _output: Vec<u8> = session.finish();
}

/// A line reader the person's profile defined before the hook still reads every line,
/// and sees whether the last command succeeded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a line reader from the profile is still called', async () => { /* ... */ });
/// ```
#[test]
fn a_line_reader_from_the_profile_is_still_called() {
    // `scratch` owns this test's disposable home and folders.
    let mut scratch: ScreenReadingScratch = ScreenReadingScratch::new("pwsh-own-line-reader");
    // `calls` is the file the profile's reader writes one status to for each line it reads.
    let calls: PathBuf = scratch.root().join("reader-calls");
    let calls_literal: String = quote_pwsh_path(&calls);
    // `$?` is read first, as PSReadLine's own function does, because every later statement replaces it.
    scratch.set_pwsh_profile_prefix(&format!(
        "Import-Module PSReadLine\nfunction global:PSConsoleHostReadLine {{\n  $succeeded = $?\n  [System.IO.File]::AppendAllText({calls_literal}, \"$succeeded`n\")\n  [Microsoft.PowerShell.PSConsoleReadLine]::ReadLine($host.Runspace, $ExecutionContext, $succeeded)\n}}"
    ));
    let config: &str = r#"{
  "lines": [
    {"start": ["folder"], "end": []},
    {"start": ["shell", "character"], "end": []}
  ]
}"#;
    scratch.write_configuration(config);
    let mut session: ScreenSession = start_pwsh_with_hook(&scratch, 120);
    let _ready: ScreenSnapshot = wait_for_prompt_ready(&mut session, "pw", WAIT_LIMIT);
    // What:
    // Each pair is a line to type and the status its successor's reader must see.
    // Why:
    // One failing command alone could pass with a reader that always sees failure.
    let lines: [(&str, &str); 2] = [
        ("Get-Item no-such-item-here", "False"),
        ("$null = 1", "True"),
    ];
    // `expected` starts with the first prompt's reader, which follows the profile's own success.
    let mut expected: Vec<&str> = vec!["True"];
    for (line, status_after) in lines {
        session.send_line(line);
        expected.push(status_after);
        let _next: ScreenSnapshot =
            session.wait_for_screen("the reader's next call", WAIT_LIMIT, |_screen| {
                let text: String = fs::read_to_string(&calls).unwrap_or_default();
                return text.lines().count() == expected.len();
            });
    }
    let recorded: String = fs::read_to_string(&calls).expect("read the reader's calls");
    let recorded_lines: Vec<&str> = recorded.lines().collect();
    assert_eq!(
        recorded_lines, expected,
        "the profile's reader must be called for every line with the last status"
    );
    let _output: Vec<u8> = session.finish();
}
