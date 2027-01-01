#![cfg(unix)]

//! What:
//! Checks what a person sees on the screen of a real interactive fish with the async-prompt hook:
//! segments land in their places as their results arrive,
//! the prompt row and typed text stay intact meanwhile,
//! a grown prompt moves the typed text down,
//! no row changes after a command starts,
//! hostile text in a segment value shows as visible names and never acts,
//! and a failed Google Cloud account rewrite shows stars of the same length.
//! Why:
//! The accepted design names these promises for the screen tests,
//! and fish shows a late result by drawing its own prompt again through a signal handler
//! rather than by the worker painting reserved rows.
//! Only real shell bytes read through an `alacritty_terminal` terminal show what fish draws.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/screen-tests-in-fish.test.ts
//! ```

use monochromatic_empty_home as _;

mod screen_reading_fixtures;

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
use std::path::{
    Path,
    PathBuf,
};

/// Import the thread sleep helper.
/// What:
/// `std::thread::sleep` pauses the calling thread for a span of time.
/// Why:
/// A deadline poll pauses between looks instead of spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: await new Promise((resolve) => setTimeout(resolve, ms));
/// ```
use std::thread;

/// Import the clock and span types.
/// What:
/// `Duration` is a time span and `Instant` a monotonic moment.
/// Why:
/// Every wait in these tests has a deadline so nothing waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.now() and setTimeout use milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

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
    INITIAL_PROMPT_MARKER,
    ScreenReadingScratch,
    ScreenSession,
    ScreenSnapshot,
    ShellOnScreen,
    WAITING_COMMAND_PROGRAM,
    WORK_FOLDER_NAME,
    slow_segment_run_json,
};

/// What:
/// The limit on every screen and shell wait in these tests.
/// `Duration` is a time span.
/// Why:
/// A stuck shell or missing result must fail with its screen instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_LIMIT = A_HANG;
/// ```
const WAIT_LIMIT: Duration = A_HANG;

/// What:
/// The fish shell segment's owner-chosen indicator word.
/// `&str` is borrowed fixed text.
/// Why:
/// Fish's rendered prompt row holds this indicator beside the prompt character,
/// so tests find the current prompt row by both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FISH_SHELL_INDICATOR = 'fi';
/// ```
const FISH_SHELL_INDICATOR: &str = "fi";

/// What:
/// Starts real interactive fish in the fixture's working folder,
/// waits for its plain prompt and sources the generated async-prompt hook.
/// `scratch` is borrowed;
/// `columns` is the pty width;
/// the returned `ScreenSession` owns the shell.
/// Why:
/// Every screen test begins with the same hook load and first hooked prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startFishWithHook(scratch: ScreenReadingScratch, columns: number): ScreenSession
/// ```
fn start_fish_with_hook(
    scratch: &ScreenReadingScratch,
    columns: u16,
) -> ScreenSession {
    // `ShellOnScreen::Fish` is the shell this test file covers.
    let shell: ShellOnScreen = ShellOnScreen::Fish;
    // `scratch.start_shell(shell, columns)` starts the real shell with its terminal emulator.
    let mut session: ScreenSession = scratch.start_shell(shell, columns);
    session.wait_for_screen("initial fish prompt", WAIT_LIMIT, |screen| {
        return screen
            .rows
            .iter()
            .any(|row| return row.contains(INITIAL_PROMPT_MARKER));
    });
    // `scratch.hook_file(shell)` writes the hook text the built program prints for fish.
    let hook_file: PathBuf = scratch.hook_file(shell);
    // `shell.source_hook_command(&hook_file)` builds the shell command that loads that hook.
    session.send_line(&shell.source_hook_command(&hook_file));
    // The first hooked prompt shows the fixture folder's row directly above the current prompt row.
    session.wait_for_screen("first hook prompt", WAIT_LIMIT, |screen| {
        // `prompt_row` is the lowest row holding fish's prompt markers, the current prompt.
        let prompt_row: Option<usize> = screen
            .rows
            .iter()
            .rposition(|row| return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯'));
        // `folder_shown` asks whether the prompt row or the row directly above it holds the folder.
        let folder_shown: bool = prompt_row.is_some_and(|index| {
            let on_prompt_row: bool = screen
                .rows
                .get(index)
                .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
            let on_row_above: bool = index
                .checked_sub(1)
                .and_then(|above| return screen.rows.get(above))
                .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
            return on_prompt_row || on_row_above;
        });
        // `cursor_on_prompt` asks whether fish placed the cursor on that prompt row.
        let cursor_on_prompt: bool = prompt_row == Some(screen.cursor_row);
        return folder_shown && cursor_on_prompt;
    });
    return session;
}

/// What:
/// Switches slow segments on and asks fish for the next prompt below the current one.
/// `session` is borrowed mutably;
/// `scratch` is borrowed.
/// Why:
/// Fish draws its configured lines from the first prompt with no reserved row limit,
/// so an empty Enter is what starts a worker after the slow marker switches the segments on.
/// Waiting below the old prompt row avoids matching the older prompt still on the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function getPromptWithSlowSegments(session: ScreenSession, scratch: ScreenReadingScratch): void
/// ```
fn get_prompt_with_slow_segments(
    session: &mut ScreenSession,
    scratch: &ScreenReadingScratch,
) {
    // `before_prompt_row` is the current prompt row before pressing the empty Enter.
    let before_prompt_row: usize = fish_prompt_row(&session.snapshot());
    // The marker switches slow segments on in the working folder.
    scratch.write_file(&scratch.work().join("slow-marker"), "");
    // An empty Enter ends the first prompt's worker and draws the next prompt.
    session.send_line("");
    // The next prompt lies below the old prompt row, with its folder row directly above it.
    session.wait_for_screen("fish prompt with slow segments", WAIT_LIMIT, |screen| {
        // `prompt_row` is the lowest row holding fish's prompt markers, the current prompt.
        let prompt_row: Option<usize> = screen
            .rows
            .iter()
            .rposition(|row| return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯'));
        // `new_prompt` asks whether that current prompt lies below the prompt before the empty Enter.
        let new_prompt: bool = prompt_row.is_some_and(|index| return index > before_prompt_row);
        // `folder_shown` asks whether the prompt row or the row directly above it holds the folder.
        let folder_shown: bool = prompt_row.is_some_and(|index| {
            let on_prompt_row: bool = screen
                .rows
                .get(index)
                .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
            let on_row_above: bool = index
                .checked_sub(1)
                .and_then(|above| return screen.rows.get(above))
                .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
            return on_prompt_row || on_row_above;
        });
        // `cursor_on_prompt` asks whether fish placed the cursor on that prompt row.
        let cursor_on_prompt: bool = prompt_row == Some(screen.cursor_row);
        return new_prompt && folder_shown && cursor_on_prompt;
    });
}

/// What:
/// Finds the bottom-most row holding fish's prompt marker and prompt character.
/// `snapshot` is borrowed;
/// `usize` is its zero-based row index.
/// Why:
/// Fish leaves older prompts above the current one on the screen,
/// so the current prompt is the last matching row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fishPromptRow(snapshot: ScreenSnapshot): number {
///   const rows = snapshot.rows;
///   for (let i = rows.length - 1; i >= 0; i--) {
///     if (rows[i].includes('fi') && rows[i].includes('❯')) return i;
///   }
///   throw new Error(`no screen row holds the fish prompt; screen:\n${snapshot.text()}`);
/// }
/// ```
fn fish_prompt_row(snapshot: &ScreenSnapshot) -> usize {
    let found: Option<usize> = snapshot
        .rows
        .iter()
        .rposition(|row| return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯'));
    // `match` takes the prompt row index or reports the whole screen.
    match found {
        Some(index) => return index,
        None => panic!(
            "no screen row holds the fish prompt; screen:\n{}",
            snapshot.text()
        ),
    }
}

/// A slow result appears in its segment's place as each result arrives,
/// while the prompt row stays intact.
#[test]
fn segments_land_in_their_places_as_their_results_arrive() {
    // `scratch` owns this test's disposable home, folders and repository.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("segments-arrive");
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
    // `session` is the live fish with the hook loaded, on a wide terminal for one-row segments.
    let mut session: ScreenSession = start_fish_with_hook(&scratch, 160);
    get_prompt_with_slow_segments(&mut session, &scratch);
    // Both slow stand-ins are running before either result is triggered.
    session.wait_for_file("second slow segment started", &started_second, WAIT_LIMIT);
    session.wait_for_file("first slow segment started", &started_first, WAIT_LIMIT);
    // `before_trigger` is the screen before either result arrives.
    let before_trigger: ScreenSnapshot = session.snapshot();
    let prompt_row: usize = fish_prompt_row(&before_trigger);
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
        prompt_text_before.contains(FISH_SHELL_INDICATOR) && prompt_text_before.contains('❯'),
        "the prompt row holds the shell marker and character: {prompt_text_before:?}"
    );
    // Trigger the second segment first; its result arrives while the first segment has no value.
    scratch.write_file(&trigger_second, "go");
    // `after_second` waits until the folder row holds the second result and the prompt row is redrawn.
    let after_second: ScreenSnapshot =
        session.wait_for_screen("second result on the segment row", WAIT_LIMIT, |screen| {
            // `prompt_row_is_current` asks whether the current lowest fish prompt stayed on its row.
            let prompt_row_is_current: bool = screen.rows.iter().rposition(|row| {
                return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯');
            }) == Some(prompt_row);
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
    // Fish redraws its own prompt in place, leaving the prompt row unchanged.
    assert_eq!(
        fish_prompt_row(&after_second),
        prompt_row,
        "there must be one current prompt row in its place; screen:\n{}",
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
        "first and second results on the segment row",
        WAIT_LIMIT,
        |screen| {
            // `prompt_row_is_current` asks whether the current lowest fish prompt stayed on its row.
            let prompt_row_is_current: bool = screen.rows.iter().rposition(|row| {
                return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯');
            }) == Some(prompt_row);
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
        fish_prompt_row(&after_first),
        prompt_row,
        "there must be one current prompt row in its place; screen:\n{}",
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

/// A slow result repaints the prompt while the prompt row and typed text stay intact and the cursor returns.
#[test]
fn prompt_row_and_typed_text_stay_intact_while_results_arrive() {
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("typed-text-intact");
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
    // `session` is the live fish with the hook loaded.
    let mut session: ScreenSession = start_fish_with_hook(&scratch, 120);
    get_prompt_with_slow_segments(&mut session, &scratch);
    session.wait_for_file("slow segment started", &started, WAIT_LIMIT);
    // Type a line without Enter so fish's line editor holds typed text on the prompt row.
    session.send("echo kept");
    // `typed_screen` is the screen after fish echoed the typed text and placed the cursor after it.
    let typed_screen: ScreenSnapshot =
        session.wait_for_screen("typed text on the prompt row", WAIT_LIMIT, |screen| {
            return screen.rows.iter().enumerate().any(|(index, row)| {
                // `row_matches` asks whether this row is the current prompt row holding the typed text.
                let row_matches: bool = row.contains(FISH_SHELL_INDICATOR)
                    && row.contains('❯')
                    && row.contains("echo kept");
                // `cursor_matches` asks whether fish placed the cursor at the typed text's end.
                let cursor_matches: bool =
                    screen.cursor_row == index && screen.cursor_column == row.chars().count();
                // `is_current_prompt` asks whether this is the lowest fish prompt row.
                let is_current_prompt: bool = screen.rows.iter().rposition(|candidate| {
                    return candidate.contains(FISH_SHELL_INDICATOR) && candidate.contains('❯');
                }) == Some(index);
                return row_matches && cursor_matches && is_current_prompt;
            });
        });
    let prompt_row: usize = fish_prompt_row(&typed_screen);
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
    // `after_result` waits until the result is shown and fish's whole prompt redraw is finished.
    let after_result: ScreenSnapshot =
        session.wait_for_screen("slow result above typed text", WAIT_LIMIT, |screen| {
            // `prompt_is_current` asks whether the current lowest fish prompt stayed on its row.
            let prompt_is_current: bool = screen.rows.iter().rposition(|row| {
                return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯');
            }) == Some(prompt_row);
            // `prompt_text_matches` asks whether the prompt row again holds the typed text.
            let prompt_text_matches: bool = screen
                .rows
                .get(prompt_row)
                .is_some_and(|row| return row == &typed_prompt_text);
            // `cursor_matches` asks whether fish returned the cursor to the typed text's end.
            let cursor_matches: bool = (screen.cursor_row, screen.cursor_column) == typed_cursor;
            // `result_on_segment_row` asks whether the segment row shows the fresh result.
            let result_on_segment_row: bool = screen.rows.get(folder_row).is_some_and(|row| {
                return row.contains(WORK_FOLDER_NAME) && row.contains("ARRIVED");
            });
            return prompt_is_current
                && prompt_text_matches
                && cursor_matches
                && result_on_segment_row;
        });
    assert_eq!(
        fish_prompt_row(&after_result),
        prompt_row,
        "fish must redraw the prompt in its place; screen:\n{}",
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

/// When a result adds a prompt row,
/// fish redraws the prompt and moves the typed text down one row.
#[test]
fn a_grown_prompt_moves_the_typed_text_down() {
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("prompt-grows");
    // `started` and `trigger` control the one slow segment's result.
    let started: PathBuf = scratch.root().join("grow-started");
    let trigger: PathBuf = scratch.root().join("grow-trigger");
    // `run` is the JSON command array for the slow segment.
    let run: String = slow_segment_run_json(&started, &trigger, "GREW");
    // `config` draws the slow segment on a row of its own above the folder and prompt row.
    // Its line takes no row while the segment has no value, so the arriving result grows the prompt.
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["slow"], "end": []}},
    {{"start": ["folder", "shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {{"when-folder-has": ["slow-marker"], "run": {run}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    // `session` is the live fish with the hook loaded.
    let mut session: ScreenSession = start_fish_with_hook(&scratch, 120);
    get_prompt_with_slow_segments(&mut session, &scratch);
    session.wait_for_file("grow segment started", &started, WAIT_LIMIT);
    // Type a line without Enter so fish holds typed text on the prompt row before the prompt grows.
    session.send("echo kept");
    // `typed_screen` is the screen after fish echoed the typed text and placed the cursor after it.
    let typed_screen: ScreenSnapshot =
        session.wait_for_screen("typed text on the one-row prompt", WAIT_LIMIT, |screen| {
            return screen.rows.iter().enumerate().any(|(index, row)| {
                // `row_matches` asks whether this row is the current prompt row holding the typed text.
                let row_matches: bool = row.contains(FISH_SHELL_INDICATOR)
                    && row.contains('❯')
                    && row.contains("echo kept");
                // `cursor_matches` asks whether fish placed the cursor at the typed text's end.
                let cursor_matches: bool =
                    screen.cursor_row == index && screen.cursor_column == row.chars().count();
                // `is_current_prompt` asks whether this is the lowest fish prompt row.
                let is_current_prompt: bool = screen.rows.iter().rposition(|candidate| {
                    return candidate.contains(FISH_SHELL_INDICATOR) && candidate.contains('❯');
                }) == Some(index);
                return row_matches && cursor_matches && is_current_prompt;
            });
        });
    let prompt_row_before: usize = fish_prompt_row(&typed_screen);
    let typed_prompt_text: String = typed_screen.rows[prompt_row_before].clone();
    let typed_cursor: (usize, usize) = (typed_screen.cursor_row, typed_screen.cursor_column);
    assert!(
        typed_prompt_text.contains("echo kept"),
        "the typed text must be on the prompt row before the result: {typed_prompt_text:?}"
    );
    assert!(
        !typed_screen.text().contains("GREW"),
        "the slow segment has no value before the result; screen:\n{}",
        typed_screen.text()
    );
    // `expected_prompt_row` is the row one below where the typed prompt waited.
    let expected_prompt_row: usize = prompt_row_before + 1;
    // `expected_cursor` is the cursor moved down with the typed text.
    let expected_cursor: (usize, usize) = (typed_cursor.0 + 1, typed_cursor.1);
    // Trigger the slow result while the typed text waits.
    scratch.write_file(&trigger, "go");
    // `after_result` waits until the grown prompt and its moved input line are fully drawn.
    let after_result: ScreenSnapshot =
        session.wait_for_screen("grown prompt with typed text", WAIT_LIMIT, |screen| {
            // `prompt_matches` asks whether the moved prompt row holds the intact typed text.
            let prompt_matches: bool = screen
                .rows
                .get(expected_prompt_row)
                .is_some_and(|row| return row == &typed_prompt_text);
            // `prompt_is_current` asks whether the moved row is the current lowest fish prompt row.
            let prompt_is_current: bool = screen.rows.iter().rposition(|row| {
                return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯');
            }) == Some(expected_prompt_row);
            // `cursor_matches` asks whether the cursor moved down with the typed text.
            let cursor_matches: bool = (screen.cursor_row, screen.cursor_column) == expected_cursor;
            // `result_row_matches` asks whether the new segment row took the row the prompt left.
            let result_row_matches: bool = screen
                .rows
                .get(prompt_row_before)
                .is_some_and(|row| return row.contains("GREW"));
            return prompt_matches && prompt_is_current && cursor_matches && result_row_matches;
        });
    let prompt_row_after: usize = fish_prompt_row(&after_result);
    assert_eq!(
        prompt_row_after,
        prompt_row_before + 1,
        "fish must move the input line down one row when the prompt grows; screen:\n{}",
        after_result.text()
    );
    assert!(
        after_result.rows[prompt_row_before].contains("GREW"),
        "the new segment row must take the row the prompt left: {:?}",
        after_result.rows[prompt_row_before]
    );
    assert_eq!(
        after_result.rows[prompt_row_after],
        typed_prompt_text,
        "the prompt row and typed text must stay intact after moving; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        (after_result.cursor_row, after_result.cursor_column),
        (typed_cursor.0 + 1, typed_cursor.1),
        "the cursor must move down with the typed text"
    );
    let _output: Vec<u8> = session.finish();
}

/// After a command starts,
/// a late slow result paints no row and leaves the screen unchanged.
#[test]
fn no_row_changes_after_a_command_starts() {
    // `scratch` owns this test's disposable home, folders and environment.
    let mut scratch: ScreenReadingScratch = ScreenReadingScratch::new("no-paint-after-command");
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
    // `session` is the live fish with the hook loaded.
    let mut session: ScreenSession = start_fish_with_hook(&scratch, 120);
    get_prompt_with_slow_segments(&mut session, &scratch);
    session.wait_for_file("slow segment started", &started, WAIT_LIMIT);
    // `prompt_row_before` is the prompt row's index before the command is typed.
    let before_command: ScreenSnapshot = session.snapshot();
    let prompt_row_before: usize = fish_prompt_row(&before_command);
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
            // `cursor_after_enter` asks whether fish moved the cursor to the next row's first column.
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
    // Release the waiting command so fish returns to a new prompt.
    scratch.write_file(&command_release, "go");
    // `after_command` waits for the next prompt's complete frame below the old prompt row.
    let after_command: ScreenSnapshot =
        session.wait_for_screen("prompt after waiting command", WAIT_LIMIT, |screen| {
            // `prompt_row` is the lowest row holding fish's prompt markers, the current prompt.
            let prompt_row: Option<usize> = screen.rows.iter().rposition(|row| {
                return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯');
            });
            // `prompt_below_old` asks whether that prompt lies below the old prompt row.
            let prompt_below_old: bool =
                prompt_row.is_some_and(|index| return index > prompt_row_before);
            // `folder_above` asks whether the segment row directly above it holds the folder.
            let folder_above: bool = prompt_row
                .and_then(|index| return index.checked_sub(1))
                .and_then(|index| return screen.rows.get(index))
                .is_some_and(|row| return row.contains(WORK_FOLDER_NAME));
            // `cursor_on_prompt` asks whether fish placed the cursor on that prompt row.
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

/// Hostile text in a slow segment value shows as visible names and never runs or clears the screen.
#[test]
fn hostile_text_in_a_segment_value_shows_as_visible_names_and_never_acts() {
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("hostile-segment-value");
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
    // `session` is the live fish with the hook loaded on a wide terminal so the value fits one row.
    let mut session: ScreenSession = start_fish_with_hook(&scratch, 300);
    get_prompt_with_slow_segments(&mut session, &scratch);
    session.wait_for_file("hostile segment started", &started, WAIT_LIMIT);
    // `before_result` is the screen and cursor before the hostile value arrives.
    let before_result: ScreenSnapshot = session.snapshot();
    let prompt_row: usize = fish_prompt_row(&before_result);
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
            // `prompt_is_current` asks whether the current lowest fish prompt stayed on its row.
            let prompt_is_current: bool = screen.rows.iter().rposition(|row| {
                return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯');
            }) == Some(prompt_row);
            // `segment_row_matches` asks whether the hostile value landed on the segment row.
            let segment_row_matches: bool = screen.rows.get(folder_row).is_some_and(|row| {
                return row.contains(WORK_FOLDER_NAME) && row.contains("^[[2J");
            });
            // `prompt_intact` asks whether the prompt row still holds fish's markers.
            let prompt_intact: bool = screen.rows.get(prompt_row).is_some_and(|row| {
                return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯');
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
        fish_prompt_row(&after_result),
        prompt_row,
        "the prompt row must stay in place; screen:\n{}",
        after_result.text()
    );
    assert!(
        after_result.rows[prompt_row].contains(FISH_SHELL_INDICATOR)
            && after_result.rows[prompt_row].contains('❯'),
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

/// A failed Google Cloud account rewrite shows stars of the account's length,
/// never the address.
#[test]
fn a_failed_account_rewrite_shows_stars_of_the_same_length() {
    // `scratch` owns this test's disposable home, folders and environment.
    let mut scratch: ScreenReadingScratch = ScreenReadingScratch::new("account-stars");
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
    // `session` is the live fish with the hook loaded on a wide terminal.
    let mut session: ScreenSession = start_fish_with_hook(&scratch, 200);
    get_prompt_with_slow_segments(&mut session, &scratch);
    // `prompt_row_before` is the current prompt row whose segment row must show the result.
    let prompt_row_before: usize = fish_prompt_row(&session.snapshot());
    // `expected_stars` is one star for each character of the account.
    let expected_stars: String = "*".repeat(account.chars().count());
    // `after_result` waits until the masked account and region reach the current prompt's segment row.
    let after_result: ScreenSnapshot = session.wait_for_screen(
        "masked account and region on the prompt",
        WAIT_LIMIT,
        |screen| {
            // `prompt_is_current` asks whether the current prompt stayed on the row it had before the result.
            let prompt_is_current: bool = screen.rows.iter().rposition(|row| {
                return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯');
            }) == Some(prompt_row_before);
            // `segment_row_matches` asks whether the row above this prompt holds the masked account and region.
            let segment_row_matches: bool =
                screen.rows.get(prompt_row_before - 1).is_some_and(|row| {
                    return row.contains(&expected_stars) && row.contains(region);
                });
            // `prompt_rows_counted` asks whether the old prompt row and one current prompt row show.
            let prompt_rows_counted: bool = screen
                .rows
                .iter()
                .filter(|row| return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯'))
                .count()
                == 2;
            // `prompt_intact` asks whether the current prompt row still holds fish's markers.
            let prompt_intact: bool = screen.rows.get(prompt_row_before).is_some_and(|row| {
                return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯');
            });
            // `shown_notice` asks whether the configuration notice is on the screen.
            // The notice names the file by its full path, so its rows are joined first: where the window cuts the path
            // depends on where the checkout is.
            let notice_text: String = screen.text_with_wrapped_rows_joined();
            let shown_notice: bool =
                notice_text.contains("prompt.jsonc") && notice_text.contains("gcloud");
            return prompt_is_current
                && segment_row_matches
                && prompt_rows_counted
                && prompt_intact
                && shown_notice;
        },
    );
    // `shown` is the whole screen text with wrapped rows joined, so no name is hidden by the window's edge.
    let shown: String = after_result.text_with_wrapped_rows_joined();
    assert!(
        !shown.contains(account),
        "the raw account must never reach the screen:\n{shown}"
    );
    let prompt_row: usize = fish_prompt_row(&after_result);
    assert_eq!(
        after_result
            .rows
            .iter()
            .filter(|row| return row.contains(FISH_SHELL_INDICATOR) && row.contains('❯'))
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
    assert!(
        after_result.rows[prompt_row].contains(FISH_SHELL_INDICATOR)
            && after_result.rows[prompt_row].contains('❯'),
        "the prompt row must stay intact: {:?}",
        after_result.rows[prompt_row]
    );
    let _output: Vec<u8> = session.finish();
}

/// A finished slow segment shows bright on fish once the prompt settles,
/// also after another redraw of the same prompt,
/// and its results go when the prompt ends.
#[test]
fn a_finished_result_shows_bright_once_the_prompt_settles() {
    // `scratch` owns this test's disposable home, folders and runtime folder.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("fish-bright-result");
    // `started` and `trigger` control the one slow segment's result.
    let started: PathBuf = scratch.root().join("bright-started");
    let trigger: PathBuf = scratch.root().join("bright-trigger");
    // `run` is the JSON command array for the slow segment.
    let run: String = slow_segment_run_json(&started, &trigger, "SEG-BRIGHT");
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
    // `session` is the live fish with the hook loaded.
    let mut session: ScreenSession = start_fish_with_hook(&scratch, 120);
    get_prompt_with_slow_segments(&mut session, &scratch);
    session.wait_for_file("slow segment started", &started, WAIT_LIMIT);
    // `before_result` is the screen before the slow result arrives.
    let before_result: ScreenSnapshot = session.snapshot();
    // `prompt_row` is the current prompt row; `folder_row` is the segment row directly above it.
    let prompt_row: usize = fish_prompt_row(&before_result);
    let folder_row: usize = prompt_row - 1;
    assert!(
        !before_result.rows[folder_row].contains("SEG-BRIGHT"),
        "the slow segment has no value before the result; screen:\n{}",
        before_result.text()
    );
    // Trigger the slow result.
    scratch.write_file(&trigger, "go");
    // `after_result` waits until the fresh result text lands on the segment row.
    let _after_result: ScreenSnapshot =
        session.wait_for_screen("slow result on the segment row", WAIT_LIMIT, |screen| {
            // `result_on_segment_row` asks whether the segment row shows the fresh result.
            let result_on_segment_row: bool = screen.rows.get(folder_row).is_some_and(|row| {
                return row.contains(WORK_FOLDER_NAME) && row.contains("SEG-BRIGHT");
            });
            return result_on_segment_row;
        });
    // What:
    // `Signal::USR1` is what the worker sends for each result, so fish draws the same prompt once more.
    // Why:
    // Two results that arrive together make fish draw twice after the last one,
    // and the second drawing used to find the results already removed.
    session.send_signal(rustix::process::Signal::USR1);
    // Let the prompt settle for a moment, so that drawing is over.
    let calm_until: Instant = Instant::now() + Duration::from_millis(500);
    while Instant::now() < calm_until {
        session.collect_for(Duration::from_millis(50));
    }
    // `settled` is the screen after the prompt settled.
    let settled: ScreenSnapshot = session.snapshot();
    assert!(
        settled.rows[folder_row].contains(WORK_FOLDER_NAME)
            && settled.rows[folder_row].contains("SEG-BRIGHT"),
        "the finished result must stay on the segment row; screen:\n{}",
        settled.text()
    );
    assert!(
        !session.row_is_dimmed(folder_row),
        "the finished result must show bright, not as the dimmed kept last value: {:?}",
        settled.rows[folder_row]
    );
    // `finish` ends the shell, and with it the prompt whose worker still holds the results.
    let _output: Vec<u8> = session.finish();
    // `runtime_deadline` bounds the wait for the worker to end and remove its folder and pipe.
    let runtime_deadline: Instant = Instant::now() + WAIT_LIMIT;
    loop {
        // `runtime_empty` asks whether the worker removed its results folder and liveness pipe.
        let runtime_empty: bool = fs::read_dir(scratch.runtime())
            .expect("list fixture runtime folder")
            .next()
            .is_none();
        if runtime_empty {
            break;
        }
        if Instant::now() >= runtime_deadline {
            panic!("runtime folder still holds entries after the shell ended");
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// A result that arrives while fish is drawing an earlier one shows without a key press.
/// fish drops a repaint asked for during a repaint,
/// so the worker must ask again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a result that arrives during a repaint still shows', async () => { /* ... */ });
/// ```
#[test]
fn a_result_that_arrives_during_a_repaint_still_shows() {
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("fish-result-during-repaint");
    // Each segment has its own pair of files that start and release its result.
    let first_started: PathBuf = scratch.root().join("first-started");
    let first_trigger: PathBuf = scratch.root().join("first-trigger");
    let second_started: PathBuf = scratch.root().join("second-started");
    let second_trigger: PathBuf = scratch.root().join("second-trigger");
    let first_run: String = slow_segment_run_json(&first_started, &first_trigger, "SEG-FIRST");
    let second_run: String = slow_segment_run_json(&second_started, &second_trigger, "SEG-SECOND");
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "first", "second"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "first": {{"when-folder-has": ["slow-marker"], "run": {first_run}}},
    "second": {{"when-folder-has": ["slow-marker"], "run": {second_run}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    let mut session: ScreenSession = start_fish_with_hook(&scratch, 160);
    get_prompt_with_slow_segments(&mut session, &scratch);
    session.wait_for_file("first segment started", &first_started, WAIT_LIMIT);
    session.wait_for_file("second segment started", &second_started, WAIT_LIMIT);
    // What:
    // `armed`, `drawing` and `go_on` are files: while the first exists, a drawing removes it,
    // writes the second and waits for the third after the hook has drawn.
    // Why:
    // fish is then in the middle of a repaint for as long as the test needs.
    let armed: PathBuf = scratch.root().join("armed");
    let drawing: PathBuf = scratch.root().join("drawing");
    let go_on: PathBuf = scratch.root().join("go-on");
    // `signal_file` is written by a fish signal handler when the worker asks fish to draw.
    let signal_file: PathBuf = scratch.root().join("signal-written");
    session.send_line(&format!(
        "functions --copy fish_prompt drawn_by_the_hook; function fish_prompt; drawn_by_the_hook; if test -e {armed}; command rm {armed}; echo > {drawing}; while not test -e {go_on}; command sleep 0.01; end; end; end; function test_signal_written --on-signal SIGUSR1; echo > {signal_file}; end",
        armed = armed.display(),
        drawing = drawing.display(),
        go_on = go_on.display(),
        signal_file = signal_file.display()
    ));
    // That line was a command, so its prompt has a worker and slow segments of its own.
    std::fs::remove_file(&first_started).ok();
    std::fs::remove_file(&second_started).ok();
    session.send_line("");
    session.wait_for_file("first segment started again", &first_started, WAIT_LIMIT);
    session.wait_for_file("second segment started again", &second_started, WAIT_LIMIT);
    session.collect_for(Duration::from_millis(300));
    scratch.write_file(&armed, "");
    scratch.write_file(&first_trigger, "go");
    session.wait_for_file("fish is drawing the first result", &drawing, WAIT_LIMIT);
    scratch.write_file(&second_trigger, "go");
    // Wait for the worker to write the second result file while fish still draws.
    session.wait_for_screen(
        "the second result's result file while fish draws",
        A_HANG,
        |_screen| return second_result_file_is_written(scratch.runtime()),
    );
    // Clear the signal marker; the worker asks fish again after its retry pause while fish still draws.
    std::fs::remove_file(&signal_file).ok();
    // Wait for the worker's signal for the second result while fish still draws.
    session.wait_for_screen(
        "the worker's signal for the second result while fish draws",
        A_HANG,
        |_screen| return signal_file.exists(),
    );
    scratch.write_file(&go_on, "");
    // No key is pressed from here on.
    let after: ScreenSnapshot =
        session.wait_for_screen("both results on the segment row", WAIT_LIMIT, |screen| {
            return screen
                .cursor_row
                .checked_sub(1)
                .and_then(|above| return screen.rows.get(above))
                .is_some_and(|row| return row.contains("SEG-FIRST") && row.contains("SEG-SECOND"));
        });
    let segment_row: usize = after.cursor_row - 1;
    assert!(
        !session.row_is_dimmed(segment_row),
        "both results must show as fresh: {:?}",
        after.rows[segment_row]
    );
    let _output: Vec<u8> = session.finish();
}

/// What:
/// Says whether the current prompt's results folder holds a finished result file whose text is `SEG-SECOND`.
/// Why:
/// The test releases fish only after the worker has written the second slow result while fish still draws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function secondResultFileIsWritten(runtime: string): boolean {
///   for (const folder of readdirSync(runtime)) {
///     const dir = join(runtime, folder);
///     if (!statSync(dir).isDirectory()) continue;
///     for (const name of readdirSync(dir)) {
///       if (!name.endsWith('.result')) continue;
///       if (readFileSync(join(dir, name), 'utf8') === 'SEG-SECOND') return true;
///     }
///   }
///   return false;
/// }
/// ```
fn second_result_file_is_written(runtime: &Path) -> bool {
    // `fs::read_dir(runtime)` lists the entries under the fixture runtime folder.
    let Ok(folders) = fs::read_dir(runtime) else {
        return false;
    };
    for folder in folders.flatten() {
        // `fs::read_dir(folder.path())` lists each candidate results folder's files.
        let Ok(entries) = fs::read_dir(folder.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            // `path` is the candidate result file's path.
            let path: PathBuf = entry.path();
            // A temporary file lacks `.result`; only a finished result has the suffix.
            if path
                .extension()
                .and_then(|extension| return extension.to_str())
                != Some("result")
            {
                continue;
            }
            // `fs::read_to_string` reads the result whole; a match names the second result.
            if fs::read_to_string(&path).is_ok_and(|text| return text == "SEG-SECOND") {
                return true;
            }
        }
    }
    return false;
}
