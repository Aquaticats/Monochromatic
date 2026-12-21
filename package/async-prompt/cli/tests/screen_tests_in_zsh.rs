#![cfg(unix)]

//! What:
//! Checks what a person sees on the screen of a real interactive zsh with the async-prompt hook:
//! segments land in their places as their results arrive,
//! the prompt row and typed text stay intact meanwhile,
//! a late result redraws the whole prompt and moves the input line when the prompt grows,
//! no row changes after a command starts,
//! hostile text in a segment value shows as visible names and never acts,
//! and a failed Google Cloud account rewrite shows stars of the same length.
//! Why:
//! The accepted design names these promises for the screen tests,
//! and zsh shows a late result by drawing its own prompt again through `zle reset-prompt`,
//! so only real zsh bytes read through an `alacritty_terminal` terminal show them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/screen-tests-in-zsh.test.ts
//! ```

mod screen_reading_fixtures;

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
/// The file-marker wait pauses between looks instead of spinning.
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
/// Every test uses disposable homes, folders and a real terminal screen.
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
    before_enter_binary,
    quote_path,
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
/// const WAIT_LIMIT = 5000;
/// ```
const WAIT_LIMIT: Duration = Duration::from_secs(5);

/// What:
/// Starts real interactive zsh in the fixture's working folder,
/// waits for its plain prompt and sources the generated async-prompt hook.
/// `scratch` is borrowed; `columns` is the pty width; the returned `ScreenSession` owns the shell.
/// Why:
/// Every screen test begins with the same hook load and first hooked prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startZshWithHook(scratch: ScreenReadingScratch, columns: number): ScreenSession
/// ```
fn start_zsh_with_hook(
    scratch: &ScreenReadingScratch,
    columns: u16,
) -> ScreenSession {
    // `ShellOnScreen::Zsh` is the shell this test file covers.
    let shell: ShellOnScreen = ShellOnScreen::Zsh;
    // `scratch.start_shell(shell, columns)` starts the real shell with its terminal emulator.
    let mut session: ScreenSession = scratch.start_shell(shell, columns);
    session.wait_for_screen("initial zsh prompt", WAIT_LIMIT, |screen| {
        return screen
            .rows
            .iter()
            .any(|row| return row.contains(INITIAL_PROMPT_MARKER));
    });
    // `scratch.hook_file(shell)` writes the hook text the built program prints for zsh.
    let hook_file: PathBuf = scratch.hook_file(shell);
    // `shell.source_hook_command(&hook_file)` builds the shell command that loads that hook.
    session.send_line(&shell.source_hook_command(&hook_file));
    // The first hooked prompt shows the fixture working folder's name and zsh's marker.
    session.wait_for_screen("first hook prompt", WAIT_LIMIT, |screen| {
        return screen.text().contains(WORK_FOLDER_NAME)
            && screen
                .rows
                .iter()
                .any(|row| return row.contains("zsh") && row.contains('❯'));
    });
    return session;
}

/// What:
/// Switches slow segments on and asks zsh for the next prompt,
/// whose worker starts the slow segments and whose rows hold zsh's markers.
/// `session` is borrowed mutably; `scratch` is borrowed.
/// Why:
/// The slow segments run only when the marker file exists,
/// and an empty Enter asks again so the next prompt's worker starts them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function getPromptWithSlowSegments(session: ScreenSession, scratch: ScreenReadingScratch): void
/// ```
fn get_prompt_with_slow_segments(
    session: &mut ScreenSession,
    scratch: &ScreenReadingScratch,
) {
    // `before_enter` is the screen before the empty Enter draws the next prompt.
    let before_enter: ScreenSnapshot = session.snapshot();
    let previous_prompt_row: usize = zsh_prompt_row(&before_enter);
    // The marker switches slow segments on in the working folder.
    scratch.write_file(&scratch.work().join("slow-marker"), "");
    // An empty Enter ends the first prompt's worker and draws the next prompt.
    session.send_line("");
    // The next prompt appears below the earlier prompt row with the shell marker and prompt character.
    session.wait_for_screen("hooked zsh prompt with slow segments", WAIT_LIMIT, |screen| {
        return screen.rows.iter().enumerate().any(|(index, row)| {
            return index > previous_prompt_row && row.contains("zsh") && row.contains('❯');
        });
    });
}

/// What:
/// Waits until a marker file exists or fails with the waited-for label and path.
/// `label` and `path` are borrowed; the wait has a fixed deadline.
/// Why:
/// Tests wait for a stand-in command to start with a bounded, explicit failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForFile(label: string, path: string): void
/// ```
fn wait_for_file(
    label: &str,
    path: &Path,
) {
    // `Instant::now() + WAIT_LIMIT` sets the deadline for this file wait.
    let deadline: Instant = Instant::now() + WAIT_LIMIT;
    while !path.exists() {
        if Instant::now() >= deadline {
            panic!("timed out waiting for {label}: {}", path.display());
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// What:
/// Finds the lowest row holding zsh's prompt marker and prompt character.
/// `snapshot` is borrowed; `usize` is its zero-based row index.
/// Why:
/// Earlier prompts stay in the screen's rows, so the current prompt is the lowest one,
/// and several tests check that redrawing a result leaves that row and its typed text intact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function zshPromptRow(snapshot: ScreenSnapshot): number {
///   return snapshot.rows.findLastIndex((row) => row.includes('zsh') && row.includes('❯'));
/// }
/// ```
fn zsh_prompt_row(snapshot: &ScreenSnapshot) -> usize {
    let found: Option<usize> = snapshot
        .rows
        .iter()
        .rposition(|row| return row.contains("zsh") && row.contains('❯'));
    // `match` takes the prompt row index or reports the whole screen.
    match found {
        Some(index) => return index,
        None => panic!(
            "no screen row holds the zsh prompt; screen:\n{}",
            snapshot.text()
        ),
    }
}

/// A slow result appears in its segment's place as each result arrives, while the prompt row stays intact.
#[test]
fn segments_land_in_their_places_as_their_results_arrive() {
    // `scratch` owns this test's disposable home, folders and repository.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("segments-arrive");
    // `scratch.repository_in(scratch.work())` makes the working folder a real Git repository.
    let _repository: PathBuf = scratch.repository_in(scratch.work());
    // `started_second`, `trigger_second`, `started_first` and `trigger_first` control the two slow results.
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
    // `session` is the live zsh with the hook loaded, on a wide terminal for one-row segments.
    let mut session: ScreenSession = start_zsh_with_hook(&scratch, 160);
    get_prompt_with_slow_segments(&mut session, &scratch);
    // Both slow stand-ins are running before either result is triggered.
    wait_for_file("second slow segment started", &started_second);
    wait_for_file("first slow segment started", &started_first);
    // `before_trigger` is the screen before either result arrives.
    let before_trigger: ScreenSnapshot = session.snapshot();
    let prompt_row: usize = zsh_prompt_row(&before_trigger);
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
        prompt_text_before.contains("zsh") && prompt_text_before.contains('❯'),
        "the prompt row holds the shell marker and character: {prompt_text_before:?}"
    );
    // Trigger the second segment first; its result arrives while the first segment has no value.
    scratch.write_file(&trigger_second, "go");
    // `after_second` waits until the folder row holds the second result.
    let after_second: ScreenSnapshot =
        session.wait_for_screen("second result on the prompt row", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.contains(WORK_FOLDER_NAME) && row.contains("SEG-SECOND"));
        });
    // The second result lands on the segment row, leaving the prompt row unchanged.
    assert_eq!(
        zsh_prompt_row(&after_second),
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
    // `after_first` waits until the folder row holds both results.
    let after_first: ScreenSnapshot = session.wait_for_screen(
        "first and second results on the prompt row",
        WAIT_LIMIT,
        |screen| {
            return screen.rows.iter().any(|row| {
                return row.contains(WORK_FOLDER_NAME)
                    && row.contains("SEG-FIRST")
                    && row.contains("SEG-SECOND");
            });
        },
    );
    assert_eq!(
        zsh_prompt_row(&after_first),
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

/// A slow result redraws zsh's prompt while the prompt row and typed text stay intact and the cursor returns.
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
    // `session` is the live zsh with the hook loaded.
    let mut session: ScreenSession = start_zsh_with_hook(&scratch, 120);
    get_prompt_with_slow_segments(&mut session, &scratch);
    wait_for_file("slow segment started", &started);
    // Type a line without Enter so zle holds typed text on the prompt row.
    session.send("echo kept");
    // `typed_screen` is the screen after zsh echoed the typed text.
    let typed_screen: ScreenSnapshot =
        session.wait_for_screen("typed text on the prompt row", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.contains("echo kept"));
        });
    let prompt_row: usize = zsh_prompt_row(&typed_screen);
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
    // `typed_prompt_text` and `typed_cursor` are the row text and cursor the result must preserve.
    let typed_prompt_text: String = typed_screen.rows[prompt_row].clone();
    let typed_cursor: (usize, usize) = (typed_screen.cursor_row, typed_screen.cursor_column);
    // Trigger the slow result while the typed text waits.
    scratch.write_file(&trigger, "go");
    // `after_result` waits until the slow result appears on the segment row.
    let after_result: ScreenSnapshot =
        session.wait_for_screen("slow result above typed text", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.contains(WORK_FOLDER_NAME) && row.contains("ARRIVED"));
        });
    assert_eq!(
        zsh_prompt_row(&after_result),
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
    let folder_row: usize = prompt_row - 1;
    assert!(
        after_result.rows[folder_row].contains(WORK_FOLDER_NAME)
            && after_result.rows[folder_row].contains("ARRIVED"),
        "the result must land on the segment row: {:?}",
        after_result.rows[folder_row]
    );
    let _output: Vec<u8> = session.finish();
}

/// A late result redraws zsh's whole prompt and moves the input line down when the prompt grows.
#[test]
fn late_result_redraws_the_whole_prompt_and_moves_the_input_line() {
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("prompt-grows");
    // `started` and `trigger` control the slow segment's result.
    let started: PathBuf = scratch.root().join("slow-started");
    let trigger: PathBuf = scratch.root().join("slow-trigger");
    let run: String = slow_segment_run_json(&started, &trigger, "ARRIVED");
    // `config` puts the slow segment on its own line, so its result adds a prompt row.
    let config: String = format!(
        r#"{{
  "lines": [
    {{"start": ["folder"], "end": []}},
    {{"start": ["slow"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {{"when-folder-has": ["slow-marker"], "run": {run}}}
  }}
}}"#
    );
    scratch.write_configuration(&config);
    // `session` is the live zsh with the hook loaded.
    let mut session: ScreenSession = start_zsh_with_hook(&scratch, 120);
    get_prompt_with_slow_segments(&mut session, &scratch);
    wait_for_file("slow segment started", &started);
    // Type a line without Enter so the input line must move with the grown prompt.
    session.send("echo moved");
    // `before_result` is the screen after zsh echoed the typed text.
    let before_result: ScreenSnapshot =
        session.wait_for_screen("typed text on the prompt row", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.contains("echo moved"));
        });
    let prompt_row_before: usize = zsh_prompt_row(&before_result);
    let typed_text_before: String = before_result.rows[prompt_row_before].clone();
    let cursor_column_before: usize = before_result.cursor_column;
    assert!(
        typed_text_before.contains("echo moved"),
        "the typed text must be on the prompt row: {typed_text_before:?}"
    );
    assert!(
        !before_result.text().contains("ARRIVED"),
        "the slow result has not arrived yet; screen:\n{}",
        before_result.text()
    );
    // Trigger the slow result; its new row must push the prompt row down one row.
    scratch.write_file(&trigger, "go");
    // `after_result` waits until the slow result appears on the screen.
    let after_result: ScreenSnapshot =
        session.wait_for_screen("slow result and moved prompt", WAIT_LIMIT, |screen| {
            return screen.text().contains("ARRIVED") && screen.text().contains("echo moved");
        });
    let prompt_row_after: usize = zsh_prompt_row(&after_result);
    assert_eq!(
        prompt_row_after,
        prompt_row_before + 1,
        "zsh must redraw its whole prompt and move the input line down; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        after_result.rows[prompt_row_after],
        typed_text_before,
        "the prompt row and typed text must move intact; screen:\n{}",
        after_result.text()
    );
    assert_eq!(
        after_result.cursor_row, prompt_row_after,
        "the cursor must move down with the input line"
    );
    assert_eq!(
        after_result.cursor_column, cursor_column_before,
        "the cursor must stay at the typed text's end"
    );
    assert_eq!(
        after_result.rows[prompt_row_after - 1].contains("ARRIVED"),
        true,
        "the slow result must sit on the new row above the prompt: {:?}",
        after_result.rows[prompt_row_after - 1]
    );
    assert!(
        after_result.rows[prompt_row_after - 2].contains(WORK_FOLDER_NAME),
        "the folder row must move down with the prompt: {:?}",
        after_result.rows[prompt_row_after - 2]
    );
    assert_eq!(
        after_result
            .rows
            .iter()
            .filter(|row| return row.contains("echo moved"))
            .count(),
        1,
        "the redraw must leave one input line; screen:\n{}",
        after_result.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// After a command starts, a late slow result paints no row and leaves the screen unchanged.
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
    // `session` is the live zsh with the hook loaded.
    let mut session: ScreenSession = start_zsh_with_hook(&scratch, 120);
    get_prompt_with_slow_segments(&mut session, &scratch);
    wait_for_file("slow segment started", &started);
    // `prompt_row_before` is the prompt row's index before the command is typed.
    let before_command: ScreenSnapshot = session.snapshot();
    let prompt_row_before: usize = zsh_prompt_row(&before_command);
    // Type a short command that prints nothing and waits for the release file.
    session.send_line(WAITING_COMMAND_PROGRAM);
    wait_for_file("waiting command started", &command_started);
    // `command_running` is the screen while the command is held with no output.
    let command_running: ScreenSnapshot =
        session.wait_for_screen("waiting command running", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.contains(WAITING_COMMAND_PROGRAM))
                && screen.cursor_row > prompt_row_before;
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
    // Release the waiting command so zsh returns to a new prompt.
    scratch.write_file(&command_release, "go");
    // `after_command` waits for the next prompt's segment row below the old prompt row.
    let after_command: ScreenSnapshot =
        session.wait_for_screen("prompt after waiting command", WAIT_LIMIT, |screen| {
            return screen.rows.iter().enumerate().any(|(index, row)| {
                return index > prompt_row_before && row.contains(WORK_FOLDER_NAME);
            });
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
    // `session` is the live zsh with the hook loaded on a wide terminal so the value fits one row.
    let mut session: ScreenSession = start_zsh_with_hook(&scratch, 300);
    get_prompt_with_slow_segments(&mut session, &scratch);
    wait_for_file("hostile segment started", &started);
    // `before_result` is the screen and cursor before the hostile value arrives.
    let before_result: ScreenSnapshot = session.snapshot();
    let prompt_row: usize = zsh_prompt_row(&before_result);
    let prompt_cursor: (usize, usize) = (before_result.cursor_row, before_result.cursor_column);
    // Trigger the hostile value.
    scratch.write_file(&trigger, "go");
    // `after_result` waits for the visible name of the erase-screen escape to appear.
    let after_result: ScreenSnapshot =
        session.wait_for_screen("hostile value shows visible names", WAIT_LIMIT, |screen| {
            return screen.text().contains("^[[2J");
        });
    // The marker file proves no command substitution in the value was ever run.
    assert!(
        !scratch.work().join(marker_name).exists(),
        "a command substitution from the segment value ran"
    );
    // `shown` is the whole screen text after the hostile value arrives.
    let shown: String = after_result.text();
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
    for expected in &expected_visible {
        assert!(
            shown.contains(expected.as_str()),
            "the screen must show {expected:?}; screen:\n{shown}"
        );
    }
    // The erase-screen sequence became text, so the folder and prompt rows still stand.
    let folder_row: usize = prompt_row - 1;
    assert!(
        after_result.rows[folder_row].contains(WORK_FOLDER_NAME)
            && after_result.rows[folder_row].contains("^[[2J"),
        "the hostile value must lie on the segment row: {:?}",
        after_result.rows[folder_row]
    );
    assert_eq!(
        zsh_prompt_row(&after_result),
        prompt_row,
        "the prompt row must stay in place; screen:\n{}",
        after_result.text()
    );
    assert!(
        after_result.rows[prompt_row].contains("zsh")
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

/// A result that arrives during a `before-enter` question waits without drawing over it and shows after a drop.
#[test]
fn a_result_arriving_during_a_question_waits_and_shows_after_a_drop() {
    // `Some(before_binary)` is the installed before-enter program, or the test skips when absent.
    let Some(before_binary) = before_enter_binary() else {
        println!("skipping a_result_arriving_during_a_question_waits_and_shows_after_a_drop: before-enter is not installed");
        return;
    };
    // `scratch` owns this test's disposable home and folders.
    let scratch: ScreenReadingScratch = ScreenReadingScratch::new("question-waits");
    // `marker_name` and `changed_name` are file names the held line and its rewrite would create.
    let marker_name: &str = "held-must-not-exist";
    let changed_name: &str = "changed-must-not-exist";
    // `rules` holds a line matching `touch held-must-not-exist` and offers `touch changed-must-not-exist`.
    let rules: String = format!(
        r#"{{
  "rules": [
    {{
      "name": "hold-line",
      "when": "^touch {marker_name}$",
      "rewrite": {{"replace": "^touch {marker_name}$", "with": "touch {changed_name}"}},
      "hold": true
    }}
  ]
}}"#
    );
    // `started` and `trigger` control the slow segment's result.
    let started: PathBuf = scratch.root().join("slow-started");
    let trigger: PathBuf = scratch.root().join("slow-trigger");
    let run: String = slow_segment_run_json(&started, &trigger, "SEG-WAITED");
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
    // `before_hook` is the real before-enter zsh hook with the hold rule installed.
    let before_hook: PathBuf = scratch.enable_before_enter(&before_binary, &rules);
    // `shell` names zsh for the session and the generated async-prompt hook.
    let shell: ShellOnScreen = ShellOnScreen::Zsh;
    // `async_hook` is this package's generated zsh hook.
    let async_hook: PathBuf = scratch.hook_file(shell);
    // `session` starts real zsh on the fixture terminal.
    let mut session: ScreenSession = scratch.start_shell(shell, 120);
    session.wait_for_screen("initial zsh prompt", WAIT_LIMIT, |screen| {
        return screen
            .rows
            .iter()
            .any(|row| return row.contains(INITIAL_PROMPT_MARKER));
    });
    // Source both hooks, with before-enter first.
    session.send_line(&format!(
        ". {}; . {}",
        quote_path(&before_hook),
        quote_path(&async_hook)
    ));
    session.wait_for_screen("both hooks loaded", WAIT_LIMIT, |screen| {
        return screen.text().contains(WORK_FOLDER_NAME)
            && screen
                .rows
                .iter()
                .any(|row| return row.contains("zsh") && row.contains('❯'));
    });
    get_prompt_with_slow_segments(&mut session, &scratch);
    wait_for_file("slow segment started", &started);
    // Type a held line and press Enter; before-enter shows its question instead of running it.
    session.send_line(&format!("touch {marker_name}"));
    session.wait_for_screen("before-enter question", WAIT_LIMIT, |screen| {
        return screen.text().contains("as you typed it");
    });
    // `question_before` is the question screen before the slow result arrives.
    let question_before: ScreenSnapshot = session.snapshot();
    assert!(
        question_before.text().contains("as you typed it")
            && !question_before.text().contains("SEG-WAITED"),
        "the question must be up before the result arrives; screen:\n{}",
        question_before.text()
    );
    // Trigger the slow result while the question is up.
    scratch.write_file(&trigger, "go");
    session.collect_for(Duration::from_millis(500));
    // `question_after` must be the same screen because zle does not poll the descriptor during the question.
    let question_after: ScreenSnapshot = session.snapshot();
    assert_eq!(
        question_after.rows,
        question_before.rows,
        "the result must not draw over the question; screen:\n{}",
        question_after.text()
    );
    assert!(
        !question_after.text().contains("SEG-WAITED"),
        "the result must wait while the question is up; screen:\n{}",
        question_after.text()
    );
    // Escape drops the held line, so no command starts and the question closes.
    session.send("\x1b");
    // `after_drop` waits until the waiting result appears on the same prompt.
    let after_drop: ScreenSnapshot =
        session.wait_for_screen("waiting result after drop", WAIT_LIMIT, |screen| {
            return screen.text().contains("SEG-WAITED");
        });
    assert!(
        !scratch.work().join(marker_name).exists() && !scratch.work().join(changed_name).exists(),
        "dropping the held line must run no command"
    );
    assert!(
        !after_drop.text().contains("as you typed it"),
        "the question must close on drop; screen:\n{}",
        after_drop.text()
    );
    let prompt_row: usize = zsh_prompt_row(&after_drop);
    assert_eq!(
        after_drop.rows[prompt_row - 1].contains("SEG-WAITED"),
        true,
        "the waited result must land on the segment row: {:?}",
        after_drop.rows[prompt_row - 1]
    );
    assert!(
        !session.row_is_dimmed(prompt_row - 1),
        "the waited result must show fresh, not as the dimmed old value: {:?}",
        after_drop.rows[prompt_row - 1]
    );
    assert!(
        after_drop.rows[prompt_row].contains("zsh") && after_drop.rows[prompt_row].contains('❯'),
        "the prompt row must stay intact: {:?}",
        after_drop.rows[prompt_row]
    );
    // The worker ends after the acknowledged result removes its results folder.
    let runtime_deadline: Instant = Instant::now() + WAIT_LIMIT;
    loop {
        let empty: bool = fs::read_dir(scratch.runtime())
            .expect("list fixture runtime folder")
            .next()
            .is_none();
        if empty {
            break;
        }
        if Instant::now() >= runtime_deadline {
            panic!("runtime folder still holds entries after the waited result");
        }
        thread::sleep(Duration::from_millis(10));
    }
    let _output: Vec<u8> = session.finish();
}

/// A failed Google Cloud account rewrite shows stars of the account's length, never the address.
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
    // `session` is the live zsh with the hook loaded on a wide terminal.
    let mut session: ScreenSession = start_zsh_with_hook(&scratch, 200);
    get_prompt_with_slow_segments(&mut session, &scratch);
    // `expected_stars` is one star for each character of the account.
    let expected_stars: String = "*".repeat(account.chars().count());
    // `after_result` waits until the masked account and region reach the prompt row.
    let after_result: ScreenSnapshot = session.wait_for_screen(
        "masked account and region on the prompt",
        WAIT_LIMIT,
        |screen| {
            return screen.text().contains(&expected_stars) && screen.text().contains(region);
        },
    );
    // `shown` is the whole screen text, including configuration notices.
    let shown: String = after_result.text();
    assert!(
        !shown.contains(account),
        "the raw account must never reach the screen:\n{shown}"
    );
    let prompt_row: usize = zsh_prompt_row(&after_result);
    let gcloud_row: usize = prompt_row - 1;
    assert_eq!(
        after_result
            .rows
            .iter()
            .skip(gcloud_row)
            .filter(|row| return row.contains("zsh") && row.contains('❯'))
            .count(),
        1,
        "there must be one prompt row below the current segment row; screen:\n{}",
        after_result.text()
    );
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
        after_result.rows[prompt_row].contains("zsh")
            && after_result.rows[prompt_row].contains('❯'),
        "the prompt row must stay intact: {:?}",
        after_result.rows[prompt_row]
    );
    let _output: Vec<u8> = session.finish();
}
