#![cfg(unix)]
//! What:
//! What a person sees on a real PowerShell 7 screen when before-enter warns,
//! rewrites,
//! asks,
//! or reports a mistake.
//! Why:
//! Searching the raw output for words stayed green while the words were written over the typed line and PSReadLine drew its line over them.

mod common;

/// Import the shared screen reading fixture.
/// What:
/// `ScreenScratch` makes disposable folders and starts a real pwsh on a pseudo-terminal whose bytes feed an `alacritty_terminal` screen;
/// `ScreenSession` sends keys and reads the screen;
/// `ScreenSnapshot` holds one screen's rows and cursor.
/// Why:
/// Every test reads the rows a person sees instead of searching raw terminal bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenScratch, ScreenSession, ScreenSnapshot } from './common/screen.ts';
/// ```
use crate::common::screen::{
    ScreenScratch,
    ScreenSession,
    ScreenSnapshot,
};

/// Import the path type.
/// What:
/// `PathBuf` owns a file path and can grow;
/// its sibling `&Path` only borrows one.
/// Why:
/// Tests name marker files under the scratch home and pass them to waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the time span type.
/// What:
/// `Duration` is a time span used as the limit of each wait.
/// Why:
/// Every wait has a deadline so nothing waits forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout uses milliseconds.
/// ```
use std::time::Duration;

/// What:
/// The limit on every screen wait in these tests.
/// Why:
/// A scripted pwsh starts quickly,
/// and a stuck shell must still fail with its screen instead of waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_LIMIT = 30000;
/// ```
const WAIT_LIMIT: Duration = Duration::from_secs(30);

/// What:
/// The prompt of most tests on screen.
/// Why:
/// Its last row marks the prompt a person sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIMPLE_PROMPT = 'ps> ';
/// ```
const SIMPLE_PROMPT: &str = "ps> ";

/// What:
/// A rule that warns on `touch warned` and changes nothing.
/// Why:
/// It produces one message the hook must put on rows of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WARNING_RULE = '{"rules":[...]}';
/// ```
const WARNING_RULE: &str = r#"{"rules":[{"name":"warn-touch","when":"^touch warned","warn":"WARN-ROW: do not touch warned"}]}"#;

/// What:
/// A rule that rewrites `typed` to `changed` in a `touch` line.
/// Why:
/// It produces the typed-line message and the rewritten line the README recording shows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RENAME_RULE = '{"rules":[...]}';
/// ```
const RENAME_RULE: &str = r#"{"rules":[{"name":"rename-typed","when":"^touch typed","rewrite":{"replace":"typed","with":"changed"}}]}"#;

/// What:
/// A rule that holds `touch typed` after offering to rewrite it.
/// Why:
/// It asks the question and lets each answer be tried on screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOLD_RULE = '{"rules":[...]}';
/// ```
const HOLD_RULE: &str = r#"{"rules":[{"name":"hold-rename","when":"^touch typed","rewrite":{"replace":"typed","with":"changed"},"warn":"WARN-HOLD: this line asks first","hold":true}]}"#;

/// What:
/// The last non-empty line of a prompt string,
/// without its trailing spaces.
/// `&str` is borrowed text (sibling:
/// `String`,
/// owned).
/// Why:
/// A prompt of two rows is found by the row where typing starts,
/// and screen rows drop trailing blank cells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptMarker(prompt: string): string {
///   return prompt.trimEnd().split('\n').at(-1)!.trimEnd();
/// }
/// ```
fn prompt_marker(prompt: &str) -> String {
    // `.lines().last()` borrows the last row of the prompt; `.unwrap_or(prompt)` handles an empty split.
    let last: &str = prompt.lines().last().unwrap_or(prompt);
    // `.trim_end()` removes the trailing space that screen rows drop.
    return String::from(last.trim_end());
}

/// What:
/// Writes the rules and starts a real pwsh with the hook loaded,
/// then waits for its first prompt on screen.
/// `scratch` and `prompt` are borrowed;
/// `rules` is borrowed;
/// `columns` and `rows` size the terminal;
/// the returned session owns the shell.
/// Why:
/// Every test begins the same way and must not type before the prompt exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startShellWithRules(scratch: ScreenScratch, rules: [string, string][], columns: number, rows: number, prompt: string): ScreenSession
/// ```
fn start_shell_with_rules(
    scratch: &ScreenScratch,
    rules: &[(&str, &str)],
    columns: u16,
    rows: u16,
    prompt: &str,
) -> ScreenSession {
    scratch.write_rules(rules);
    // `start_shell` writes the hook load line and starts pwsh on the pseudo-terminal.
    let mut session: ScreenSession = scratch.start_shell(columns, rows, prompt, true);
    // `marker` is the text of the prompt row where a person types.
    let marker: String = prompt_marker(prompt);
    session.wait_for_screen("first prompt", WAIT_LIMIT, |screen| {
        return screen
            .rows
            .iter()
            .any(|row| return row.trim_end().starts_with(marker.as_str()));
    });
    return session;
}

/// What:
/// Finds the row with the given text after trimming trailing spaces.
/// `snapshot` and `expected` are borrowed;
/// `Option<usize>` is the zero-based row (sibling:
/// a plain number,
/// which would need a sentinel for "none").
/// Why:
/// A test names the message row and the prompt rows it must lie between.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowIndex(snapshot: ScreenSnapshot, expected: string): number | undefined {
///   return snapshot.rows.findIndex((row) => row.trimEnd() === expected);
/// }
/// ```
fn row_index(
    snapshot: &ScreenSnapshot,
    expected: &str,
) -> Option<usize> {
    return snapshot
        .rows
        .iter()
        .position(|row| return row.trim_end() == expected);
}

/// What:
/// Waits until the shell shows a new prompt below a pass-through row and returns that screen.
/// `session` is borrowed mutably;
/// `marker` is borrowed;
/// `not_before` is a row index the new prompt must lie below.
/// Why:
/// A command that creates no output still ends with a fresh prompt,
/// and waiting for it proves the command finished.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForPromptBelow(session: ScreenSession, marker: string, not_before: number): ScreenSnapshot
/// ```
fn wait_for_prompt_below(
    session: &mut ScreenSession,
    marker: &str,
    not_before: usize,
) -> ScreenSnapshot {
    return session.wait_for_screen("fresh prompt below", WAIT_LIMIT, |screen| {
        return screen.rows.iter().enumerate().any(|(index, row)| {
            return index > not_before && row.trim_end() == marker && screen.cursor_row == index;
        });
    });
}

/// What:
/// Prints enough lines to push the prompt onto the screen's last row.
/// `session` is borrowed mutably;
/// `marker` is borrowed;
/// `rows` is the screen height;
/// the returned snapshot shows the prompt at the bottom.
/// Why:
/// A question that draws below a bottom-row prompt must scroll the screen,
/// and PSReadLine has to remember the row where its text landed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fillScreenToLastRow(session: ScreenSession, marker: string, rows: number): ScreenSnapshot
/// ```
fn fill_screen_to_last_row(
    session: &mut ScreenSession,
    marker: &str,
    rows: u16,
) -> ScreenSnapshot {
    let count: u16 = rows + 10;
    session.send_line(&format!(
        "1..{count} | ForEach-Object {{ Write-Host \"fill $_\" }}"
    ));
    let last: usize = usize::from(rows - 1);
    return session.wait_for_screen("prompt on the last row", WAIT_LIMIT, |screen| {
        return screen.cursor_row == last
            && screen.rows[last].trim_end() == marker
            && screen.rows[last - 1].contains("fill");
    });
}

/// The sentence shown when the program is missing stands on its own row below the typed line,
/// and the prompt is redrawn below it.
#[test]
fn a_missing_program_sentence_stands_on_its_own_row() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-missing-program");
    let mut session: ScreenSession = start_shell_with_rules(&scratch, &[], 80, 16, SIMPLE_PROMPT);
    scratch.remove_before_enter();
    session.send_line("touch ran");
    let ran: PathBuf = scratch.home().join("ran");
    session.wait_for_file("the ran file", &ran, WAIT_LIMIT);
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    let screen: ScreenSnapshot = wait_for_prompt_below(&mut session, &marker, 0);
    let sentence: &str = "before-enter: command not found; commands run without checks";
    let sentence_row: usize = row_index(&screen, sentence).unwrap_or_else(|| {
        panic!(
            "the missing-program sentence has its own row:\n{}",
            screen.text()
        )
    });
    assert!(
        sentence_row > 0 && screen.rows[sentence_row - 1].trim_end() == "ps> touch ran",
        "the sentence stands directly below the typed line:\n{}",
        screen.text()
    );
    let redrawn_row: usize = screen
        .rows
        .iter()
        .enumerate()
        .rposition(|(index, row)| return index > sentence_row && row.trim_end() == "ps> touch ran")
        .unwrap_or_else(|| {
            panic!(
                "the line to run stands at a prompt below the sentence:\n{}",
                screen.text()
            )
        });
    assert!(
        redrawn_row > sentence_row,
        "the redrawn line lies below the sentence:\n{}",
        screen.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// What:
/// Waits for a fresh empty prompt after a question cleared its rows and its line ran.
/// `session` is borrowed mutably;
/// `marker` is borrowed;
/// the returned snapshot is the matching screen.
/// Why:
/// The new prompt is the first empty prompt row after the question rows disappeared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForScreenAfterQuestion(session: ScreenSession, marker: string): ScreenSnapshot
/// ```
fn wait_for_screen_after_question(
    session: &mut ScreenSession,
    marker: &str,
) -> ScreenSnapshot {
    return session.wait_for_screen("fresh prompt after the question", WAIT_LIMIT, |screen| {
        return !screen.text().contains("Esc/Ctrl+C drop")
            && screen.rows.iter().enumerate().any(|(index, row)| {
                return row.trim_end() == marker && screen.cursor_row == index;
            });
    });
}

/// A warning appears on its own row on a fresh screen,
/// and the line to run stands at a prompt below it.
#[test]
fn a_message_stands_on_its_own_row_on_a_fresh_screen() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-fresh-message");
    let mut session: ScreenSession = start_shell_with_rules(
        &scratch,
        &[("warn.jsonc", WARNING_RULE)],
        80,
        20,
        SIMPLE_PROMPT,
    );
    session.send_line("touch warned");
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    let warned: PathBuf = scratch.home().join("warned");
    session.wait_for_file("the warned file", &warned, WAIT_LIMIT);
    let screen: ScreenSnapshot = wait_for_prompt_below(&mut session, &marker, 0);
    let message: &str = "before-enter: rule \"warn-touch\": WARN-ROW: do not touch warned";
    // `warning_row` is where the warning stands, and must be the whole row.
    let warning_row: usize = row_index(&screen, message)
        .unwrap_or_else(|| panic!("the warning has no row of its own:\n{}", screen.text()));
    assert_eq!(
        screen.rows[warning_row].trim_end(),
        message,
        "the warning holds its whole row:\n{}",
        screen.text()
    );
    let typed_row: usize = row_index(&screen, "ps> touch warned")
        .unwrap_or_else(|| panic!("the typed line is above the message:\n{}", screen.text()));
    assert!(
        typed_row < warning_row,
        "the typed line stays above the warning:\n{}",
        screen.text()
    );
    let redrawn_row: usize = screen
        .rows
        .iter()
        .enumerate()
        .rposition(|(index, row)| {
            return index > warning_row && row.trim_end() == "ps> touch warned";
        })
        .unwrap_or_else(|| panic!("no rewritten prompt below the warning:\n{}", screen.text()));
    assert!(
        redrawn_row > warning_row,
        "the line to run stands below the warning:\n{}",
        screen.text()
    );
    assert!(
        screen.rows.iter().enumerate().any(|(index, row)| {
            return index > redrawn_row && row.trim_end() == marker;
        }),
        "a fresh prompt follows the run line:\n{}",
        screen.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// A message scrolls the screen when the prompt stands in its last row,
/// and the rewritten line still stands whole at the prompt below the message.
#[test]
fn a_message_scrolls_when_the_prompt_is_in_the_last_row() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-last-row");
    let mut session: ScreenSession = start_shell_with_rules(
        &scratch,
        &[("rename.jsonc", RENAME_RULE)],
        60,
        10,
        SIMPLE_PROMPT,
    );
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    session.send_line("1..30 | ForEach-Object { Write-Host \"fill $_\" }");
    let filled: ScreenSnapshot =
        session.wait_for_screen("prompt on the last row", WAIT_LIMIT, |screen| {
            return screen.cursor_row == 9
                && screen.rows[9].trim_end() == marker
                && screen.rows[8].contains("fill");
        });
    assert_eq!(
        filled.rows.len(),
        10,
        "the test screen has ten rows:\n{}",
        filled.text()
    );
    session.send_line("touch typed");
    let changed: PathBuf = scratch.home().join("changed");
    session.wait_for_file("the changed file", &changed, WAIT_LIMIT);
    let screen: ScreenSnapshot = wait_for_prompt_below(&mut session, &marker, 0);
    let message: &str = "before-enter: you typed: touch typed";
    let warning_row: usize = row_index(&screen, message)
        .unwrap_or_else(|| panic!("the message has no row of its own:\n{}", screen.text()));
    assert_eq!(
        screen.rows[warning_row].trim_end(),
        message,
        "the message holds its whole row after scrolling:\n{}",
        screen.text()
    );
    let typed_row: usize = row_index(&screen, "ps> touch typed")
        .unwrap_or_else(|| panic!("the typed line stays above the message:\n{}", screen.text()));
    assert!(
        typed_row < warning_row,
        "the typed line stays above the message:\n{}",
        screen.text()
    );
    let redrawn_row: usize = row_index(&screen, "ps> touch changed").unwrap_or_else(|| {
        panic!(
            "the changed line has its own prompt row:\n{}",
            screen.text()
        )
    });
    assert!(
        redrawn_row > warning_row,
        "the changed line stands below the message:\n{}",
        screen.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// A typed line wider than the screen keeps every character,
/// and the message below it starts at the left edge instead of after the typed text.
#[test]
fn a_typed_line_longer_than_the_width_stays_whole() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-long-line");
    let rules: &str = r#"{"rules":[{"name":"rename-long","when":"^touch long","rewrite":{"replace":"typed","with":"rewritten"}}]}"#;
    let mut session: ScreenSession =
        start_shell_with_rules(&scratch, &[("long.jsonc", rules)], 40, 16, SIMPLE_PROMPT);
    let typed: String = format!("touch long-name-{}-typed", "a".repeat(45));
    let rewritten: String = typed.replace("typed", "rewritten");
    session.send_line(&typed);
    let changed: PathBuf = scratch
        .home()
        .join(format!("long-name-{}-rewritten", "a".repeat(45)));
    session.wait_for_file("the changed long file", &changed, WAIT_LIMIT);
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    let screen: ScreenSnapshot = wait_for_prompt_below(&mut session, &marker, 0);
    let joined: String = screen.text_with_wrapped_rows_joined();
    let message: String = format!("before-enter: you typed: {typed}");
    assert!(
        joined.contains(&message),
        "the full typed line message shows:\n{joined}"
    );
    assert!(
        joined.contains(&rewritten),
        "the rewritten line shows whole:\n{joined}"
    );
    let message_row: usize = screen
        .rows
        .iter()
        .position(|row| return row.starts_with("before-enter: you typed: touch long"))
        .unwrap_or_else(|| panic!("the message starts at the left edge:\n{}", screen.text()));
    assert!(
        screen.rows[message_row].starts_with("before-enter: you typed: touch long"),
        "no typed text stands in front of the message: {:?}",
        screen.rows[message_row]
    );
    assert!(
        screen
            .rows
            .iter()
            .any(|row| return row.trim_end() == marker),
        "a prompt follows the long line:\n{}",
        screen.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// A prompt of two rows is redrawn whole below the message,
/// with the rewritten line on its second row.
#[test]
fn a_prompt_of_two_rows_is_redrawn_below_the_message() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-two-row-prompt");
    let prompt: &str = "top-line\nps> ";
    let mut session: ScreenSession =
        start_shell_with_rules(&scratch, &[("rename.jsonc", RENAME_RULE)], 60, 16, prompt);
    let marker: String = prompt_marker(prompt);
    session.send_line("touch typed");
    let changed: PathBuf = scratch.home().join("changed");
    session.wait_for_file("the changed file", &changed, WAIT_LIMIT);
    let screen: ScreenSnapshot = wait_for_prompt_below(&mut session, &marker, 0);
    let message: &str = "before-enter: you typed: touch typed";
    let message_row: usize = row_index(&screen, message)
        .unwrap_or_else(|| panic!("the message has its own row:\n{}", screen.text()));
    assert_eq!(
        screen.rows[message_row].trim_end(),
        message,
        "the message stands below the typed line:\n{}",
        screen.text()
    );
    let redrawn_row: usize = screen
        .rows
        .iter()
        .enumerate()
        .rposition(|(index, row)| {
            return index > message_row && row.trim_end() == "ps> touch changed";
        })
        .unwrap_or_else(|| {
            panic!(
                "the changed line stands on a redrawn prompt:\n{}",
                screen.text()
            )
        });
    assert!(
        redrawn_row > 0 && screen.rows[redrawn_row - 1].trim_end() == "top-line",
        "the upper row of the two-row prompt stands above the changed line:\n{}",
        screen.text()
    );
    assert!(
        message_row < redrawn_row,
        "the message lies above the redrawn prompt:\n{}",
        screen.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// A line rewritten while the cursor stands in its middle is redrawn whole at a prompt below the message.
#[test]
fn a_line_changed_while_the_cursor_is_in_its_middle_stays_whole() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-cursor-middle");
    let rules: &str = r#"{"rules":[{"name":"rename-alpha","when":"^touch alpha","rewrite":{"replace":"alpha","with":"changed-alpha"}}]}"#;
    let mut session: ScreenSession =
        start_shell_with_rules(&scratch, &[("alpha.jsonc", rules)], 80, 16, SIMPLE_PROMPT);
    session.send("touch alpha beta");
    let _typed_screen: ScreenSnapshot =
        session.wait_for_screen("typed line at the prompt", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.trim_end() == "ps> touch alpha beta");
        });
    session.send("\x1b[D\x1b[D\x1b[D\x1b[D\x1b[D");
    let middle_screen: ScreenSnapshot =
        session.wait_for_screen("cursor in the middle", WAIT_LIMIT, |screen| {
            let row: usize = screen
                .rows
                .iter()
                .position(|row| return row.trim_end() == "ps> touch alpha beta")
                .unwrap_or(usize::MAX);
            return row != usize::MAX
                && screen.cursor_row == row
                && screen.cursor_column < "ps> touch alpha beta".len();
        });
    assert!(
        middle_screen.cursor_column < "ps> touch alpha beta".len(),
        "the cursor stood in the middle of the typed text"
    );
    session.send("\r");
    let changed: PathBuf = scratch.home().join("changed-alpha");
    session.wait_for_file("the changed alpha file", &changed, WAIT_LIMIT);
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    let screen: ScreenSnapshot = wait_for_prompt_below(&mut session, &marker, 0);
    let message: &str = "before-enter: you typed: touch alpha beta";
    let message_row: usize = row_index(&screen, message)
        .unwrap_or_else(|| panic!("the message has its own row:\n{}", screen.text()));
    assert_eq!(
        screen.rows[message_row].trim_end(),
        message,
        "the message is not cut by the cursor's old place:\n{}",
        screen.text()
    );
    let rewritten_row: usize =
        row_index(&screen, "ps> touch changed-alpha beta").unwrap_or_else(|| {
            panic!(
                "the rewritten line stands whole at the prompt:\n{}",
                screen.text()
            )
        });
    assert!(
        rewritten_row > message_row,
        "the rewritten line lies below the message:\n{}",
        screen.text()
    );
    assert!(
        screen
            .rows
            .iter()
            .any(|row| return row.trim_end() == "ps> touch alpha beta"),
        "the typed line stays whole above the message:\n{}",
        screen.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// A question stands below the typed line,
/// and running the marked line leaves that line whole at the prompt above a fresh prompt.
#[test]
fn a_question_runs_the_marked_line_and_clears_its_rows() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-question-run");
    let mut session: ScreenSession = start_shell_with_rules(
        &scratch,
        &[("hold.jsonc", HOLD_RULE)],
        80,
        16,
        SIMPLE_PROMPT,
    );
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    let _filled: ScreenSnapshot = fill_screen_to_last_row(&mut session, &marker, 16);
    session.send_line("touch typed");
    let asked: ScreenSnapshot = session.wait_for_screen("the question", WAIT_LIMIT, |screen| {
        return screen.text().contains("Esc/Ctrl+C drop");
    });
    let typed_row: usize = row_index(&asked, "ps> touch typed")
        .unwrap_or_else(|| panic!("the typed line stands at its prompt:\n{}", asked.text()));
    let warn_row: usize = asked
        .rows
        .iter()
        .position(|row| return row.contains("WARN-HOLD"))
        .unwrap_or_else(|| panic!("the question shows its warning:\n{}", asked.text()));
    assert!(
        warn_row > typed_row,
        "the question stands below the typed line:\n{}",
        asked.text()
    );
    assert!(
        asked.text().contains("touch changed"),
        "the question offers the rewritten line:\n{}",
        asked.text()
    );
    session.send("\r");
    let changed: PathBuf = scratch.home().join("changed");
    session.wait_for_file("the changed file", &changed, WAIT_LIMIT);
    let screen: ScreenSnapshot = wait_for_screen_after_question(&mut session, &marker);
    let prompt_row: usize = screen
        .rows
        .iter()
        .rposition(|row| return row.trim_end() == "ps> touch changed")
        .unwrap_or_else(|| {
            panic!(
                "the rewritten line stands whole at its prompt:\n{}",
                screen.text()
            )
        });
    assert!(
        !screen.text().contains("Esc/Ctrl+C drop") && !screen.text().contains("WARN-HOLD"),
        "the question rows are gone:\n{}",
        screen.text()
    );
    assert!(
        screen.rows.iter().enumerate().any(|(index, row)| {
            return index > prompt_row && row.trim_end() == marker;
        }),
        "a fresh prompt follows the run line:\n{}",
        screen.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// A question answered with `0` runs the typed line as it was typed.
#[test]
fn a_question_can_run_the_typed_line() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-question-typed");
    let mut session: ScreenSession = start_shell_with_rules(
        &scratch,
        &[("hold.jsonc", HOLD_RULE)],
        80,
        16,
        SIMPLE_PROMPT,
    );
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    let _filled: ScreenSnapshot = fill_screen_to_last_row(&mut session, &marker, 16);
    session.send_line("touch typed");
    session.wait_for_screen("the question", WAIT_LIMIT, |screen| {
        return screen.text().contains("Esc/Ctrl+C drop");
    });
    session.send("0");
    let typed: PathBuf = scratch.home().join("typed");
    session.wait_for_file("the typed file", &typed, WAIT_LIMIT);
    let screen: ScreenSnapshot = wait_for_screen_after_question(&mut session, &marker);
    assert!(
        row_index(&screen, "ps> touch typed").is_some(),
        "the typed line stands whole at its prompt:\n{}",
        screen.text()
    );
    let prompt_row: usize = row_index(&screen, "ps> touch typed").unwrap_or(usize::MAX);
    assert!(
        screen.rows.iter().enumerate().any(|(index, row)| {
            return index > prompt_row && row.trim_end() == marker;
        }),
        "a fresh prompt follows the run line:\n{}",
        screen.text()
    );
    assert!(
        !screen.text().contains("Esc/Ctrl+C drop"),
        "the question rows are gone:\n{}",
        screen.text()
    );
    let _output: Vec<u8> = session.finish();
}

/// A question answered with Tab leaves the marked line at the prompt for editing.
#[test]
fn a_question_can_edit_the_marked_line_at_the_prompt() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-question-edit");
    let mut session: ScreenSession = start_shell_with_rules(
        &scratch,
        &[("hold.jsonc", HOLD_RULE)],
        80,
        16,
        SIMPLE_PROMPT,
    );
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    let _filled: ScreenSnapshot = fill_screen_to_last_row(&mut session, &marker, 16);
    session.send_line("touch typed");
    session.wait_for_screen("the question", WAIT_LIMIT, |screen| {
        return screen.text().contains("Esc/Ctrl+C drop");
    });
    session.send("\t");
    let edited: ScreenSnapshot =
        session.wait_for_screen("edited line at the prompt", WAIT_LIMIT, |screen| {
            return screen
                .rows
                .iter()
                .any(|row| return row.trim_end() == "ps> touch changed")
                && !screen.text().contains("Esc/Ctrl+C drop");
        });
    let prompt_row: usize = row_index(&edited, "ps> touch changed").unwrap_or_else(|| {
        panic!(
            "the edited line stands whole at its prompt:\n{}",
            edited.text()
        )
    });
    assert_eq!(
        edited.cursor_row,
        prompt_row,
        "the cursor stays on the edited prompt row:\n{}",
        edited.text()
    );
    session.send("-more");
    let made: PathBuf = scratch.home().join("changed-more");
    session.send("\r");
    session.wait_for_file("the edited file", &made, WAIT_LIMIT);
    assert!(!scratch.home().join("typed").exists());
    let _output: Vec<u8> = session.finish();
}

/// A question answered with Escape drops the line and leaves an empty prompt.
#[test]
fn a_question_can_drop_the_line_and_leave_a_prompt() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-question-drop");
    let mut session: ScreenSession = start_shell_with_rules(
        &scratch,
        &[("hold.jsonc", HOLD_RULE)],
        80,
        16,
        SIMPLE_PROMPT,
    );
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    let _filled: ScreenSnapshot = fill_screen_to_last_row(&mut session, &marker, 16);
    session.send_line("touch typed");
    session.wait_for_screen("the question", WAIT_LIMIT, |screen| {
        return screen.text().contains("Esc/Ctrl+C drop");
    });
    session.send("\x1b");
    let dropped: ScreenSnapshot =
        session.wait_for_screen("empty prompt after drop", WAIT_LIMIT, |screen| {
            return !screen.text().contains("Esc/Ctrl+C drop")
                && screen
                    .rows
                    .iter()
                    .any(|row| return row.trim_end() == marker);
        });
    assert!(
        !dropped.text().contains("ps> touch typed")
            && !dropped.text().contains("ps> touch changed"),
        "the dropped line is gone from the prompt:\n{}",
        dropped.text()
    );
    let next: PathBuf = scratch.home().join("next");
    session.send_line("touch next");
    session.wait_for_file("the next file", &next, WAIT_LIMIT);
    let _output: Vec<u8> = session.finish();
}

/// A mistake in a rule file stands on its own rows and the typed line still runs below it.
#[test]
fn a_rule_mistake_stands_on_its_own_rows() {
    let scratch: ScreenScratch = ScreenScratch::new("pwsh-screen-rule-mistake");
    let mut session: ScreenSession = start_shell_with_rules(
        &scratch,
        &[("broken.jsonc", "{not json")],
        70,
        18,
        SIMPLE_PROMPT,
    );
    session.send_line("touch ran");
    let ran: PathBuf = scratch.home().join("ran");
    session.wait_for_file("the ran file", &ran, WAIT_LIMIT);
    let marker: String = prompt_marker(SIMPLE_PROMPT);
    let screen: ScreenSnapshot = wait_for_prompt_below(&mut session, &marker, 0);
    let joined: String = screen.text_with_wrapped_rows_joined();
    let mistake_line: &str = joined
        .lines()
        .find(|line| return line.contains("not valid .jsonc"))
        .unwrap_or_else(|| panic!("the mistake shows on the screen:\n{joined}"));
    assert!(
        mistake_line.trim_start().starts_with('/'),
        "the mistake line starts at the left edge with its file path, not behind typed text: {mistake_line:?}\n{}",
        screen.text()
    );
    let typed_row: usize = row_index(&screen, "ps> touch ran").unwrap_or_else(|| {
        panic!(
            "the typed line stands above the mistake:\n{}",
            screen.text()
        )
    });
    let mistake_row: usize = screen
        .rows
        .iter()
        .position(|row| return row.contains("broken.jsonc"))
        .unwrap_or_else(|| panic!("the mistake has its own row:\n{}", screen.text()));
    assert!(
        screen.rows[typed_row + 1].trim_end().starts_with('/'),
        "the mistake block starts at the left edge below the typed line: {:?}",
        screen.rows[typed_row + 1]
    );
    assert!(
        !screen.rows[mistake_row].contains("ps> touch ran"),
        "the typed line does not stand in front of the mistake: {:?}",
        screen.rows[mistake_row]
    );
    let redrawn_row: usize = screen
        .rows
        .iter()
        .enumerate()
        .rposition(|(index, row)| return index > mistake_row && row.trim_end() == "ps> touch ran")
        .unwrap_or_else(|| {
            panic!(
                "the typed line stands at a prompt below the mistake:\n{}",
                screen.text()
            )
        });
    assert!(
        redrawn_row > mistake_row,
        "the line to run stands below the mistake:\n{}",
        screen.text()
    );
    let _output: Vec<u8> = session.finish();
}
