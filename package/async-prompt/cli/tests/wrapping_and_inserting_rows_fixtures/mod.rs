#![allow(dead_code)]
//! What:
//! Shared helpers for the screen tests of wrapped segments and inserted rows:
//! the prompt's two-row configuration,
//! a long late value,
//! a prompt-row finder,
//! and a filler command that moves the prompt to the screen's bottom row.
//! Why:
//! The bash and PowerShell screen tests check the same overflow and bottom-row behaviour,
//! and only real shell sessions read through `alacritty_terminal` show it.

/// Import the terminal screen session types.
/// What:
/// `ScreenSession` types into a real shell and reads its emulated screen,
/// and `ScreenSnapshot` owns one screen's rows and cursor.
/// Why:
/// The shared helpers type and fill the real shell screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScreenSession, ScreenSnapshot } from '../screen_reading_fixtures/mod.ts';
/// ```
use crate::screen_reading_fixtures::{
    ScreenSession,
    ScreenSnapshot,
};

/// What:
/// A late segment value wider than the screen test window,
/// so it wraps onto more rows.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned and growable).
/// Why:
/// A result over the window width forces the layout to grow rows above the prompt row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OVERFLOW_RESULT = 'LATE-OVERFLOW-VALUE-...';
/// ```
pub const OVERFLOW_RESULT: &str = "LATE-OVERFLOW-VALUE-0123456789-ABCDEFGHIJKLMNOPQRSTUVWXYZ-END-MARKER-0123456789-ABCDEFGHIJKLMNOPQRSTUVWXYZ-END-SECOND-HALF-0123456789-ABCDEFGHIJKLMNOPQRSTUVWXYZ-FINAL-END";

/// What:
/// The terminal column count the wrapping and insertion screen tests use.
/// `u16` is the pseudo-terminal column type (siblings:
/// `usize`,
/// `u32`);
/// it is wide enough for the fixture's folder row,
/// while the long result is wider.
/// Why:
/// The folder row stays one row while the longer result wraps and needs inserted rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WRAPPING_SCREEN_WIDTH = 160;
/// ```
pub const WRAPPING_SCREEN_WIDTH: u16 = 160;

/// What:
/// Builds the configuration with the folder and slow segment on the first line
/// and shell and character on the second line.
/// `run_json` is borrowed JSON for the slow segment's command array;
/// `String` is the owned JSONC configuration text.
/// Why:
/// The first prompt shows the fixture folder for the shell-start wait,
/// while the slow segment's long result wraps and grows rows above the prompt row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function overflowConfiguration(runJson: string): string {
///   return `{"lines":[{"start":["folder","slow"],"end":[]},{"start":["shell","character"],"end":[]}],"segments":{"slow":{"when-folder-has":["slow-marker"],"run":${runJson}}}}`;
/// }
/// ```
pub fn overflow_configuration(run_json: &str) -> String {
    return format!(
        r#"{{
  "lines": [
    {{"start": ["folder", "slow"], "end": []}},
    {{"start": ["shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {{"when-folder-has": ["slow-marker"], "run": {run_json}}}
  }}
}}"#
    );
}

/// What:
/// Builds the configuration with the slow segment alone on the first line
/// and folder,
/// shell and character on the prompt line.
/// `run_json` is borrowed JSON for the slow segment's command array;
/// `String` is the owned JSONC configuration text.
/// Why:
/// The wrapped long segment gets rows of its own above the prompt row while the folder stays visible on the prompt row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wideResultConfiguration(runJson: string): string {
///   return `{"lines":[{"start":["slow"],"end":[]},{"start":["folder","shell","character"],"end":[]}],"segments":{"slow":{"when-folder-has":["slow-marker"],"run":${runJson}}}}`;
/// }
/// ```
pub fn wide_result_configuration(run_json: &str) -> String {
    return format!(
        r#"{{
  "lines": [
    {{"start": ["slow"], "end": []}},
    {{"start": ["folder", "shell", "character"], "end": []}}
  ],
  "segments": {{
    "slow": {{"when-folder-has": ["slow-marker"], "run": {run_json}}}
  }}
}}"#
    );
}

/// What:
/// Finds the lowest screen row holding the shell's prompt marker and prompt character.
/// `snapshot` is borrowed;
/// `shell_marker` is borrowed;
/// `Option<usize>` is the zero-based row index or `None` when no prompt row is painted.
/// Why:
/// Tests check the current prompt row after rows are inserted above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findPromptRow(snapshot: ScreenSnapshot, shellMarker: string): number | undefined {
///   for (let row = snapshot.rows.length - 1; row >= 0; row--) {
///     if (snapshot.rows[row].includes(shellMarker) && snapshot.rows[row].includes('❯')) return row;
///   }
///   return undefined;
/// }
/// ```
pub fn find_prompt_row(
    snapshot: &ScreenSnapshot,
    shell_marker: &str,
) -> Option<usize> {
    // `.iter().rposition(...)` walks rows from the bottom and returns the first matching index.
    return snapshot
        .rows
        .iter()
        .rposition(|row| return row.contains(shell_marker) && row.contains('❯'));
}

/// What:
/// Waits until the screen shows the shell's prompt row with the cursor resting on it.
/// `session` is borrowed mutably;
/// `shell_marker` is borrowed;
/// `wait_limit` is copied;
/// `ScreenSnapshot` is the matching screen.
/// Why:
/// Typing and triggering a result need the shell ready at its finished prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForPromptReady(session: ScreenSession, shellMarker: string, waitLimitMs: number): ScreenSnapshot {
///   return session.waitForScreen('prompt ready', waitLimitMs, (screen) => {
///     const row = findPromptRow(screen, shellMarker);
///     return row !== undefined && screen.cursorRow === row;
///   });
/// }
/// ```
pub fn wait_for_prompt_ready(
    session: &mut ScreenSession,
    shell_marker: &str,
    wait_limit: std::time::Duration,
) -> ScreenSnapshot {
    // `session.wait_for_screen(...)` waits for the prompt row and cursor to line up.
    return session.wait_for_screen(
        "prompt ready",
        wait_limit,
        |screen| {
            // `find_prompt_row(screen, shell_marker)` gives the current prompt row, if painted.
            let prompt_row: Option<usize> = find_prompt_row(screen, shell_marker);
            // `prompt_row.is_some_and(...)` checks the cursor sits on that same row.
            return prompt_row.is_some_and(|index| return screen.cursor_row == index);
        },
    );
}

/// What:
/// Checks that the whole result text appears across the screen rows and no row carries `…`.
/// `snapshot` is borrowed;
/// `result` is borrowed.
/// Why:
/// Wrapped rows join end to end,
/// so concatenating their trimmed text must hold every character of the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assertResultShownWithoutCut(snapshot: ScreenSnapshot, result: string): void {
///   const joined = snapshot.rows.map((row) => row.trimEnd()).join('');
///   if (!joined.includes(result)) throw new Error('missing result');
///   if (snapshot.text().includes('…')) throw new Error('cut mark found');
/// }
/// ```
pub fn assert_result_shown_without_cut(
    snapshot: &ScreenSnapshot,
    result: &str,
) {
    // `String::new()` starts the owned joined row text.
    let mut joined: String = String::new();
    // `for row in &snapshot.rows` appends each row without its trailing blank cells.
    for row in &snapshot.rows {
        // `row.trim_end()` borrows the row without trailing whitespace, and `.push_str` appends it.
        joined.push_str(row.trim_end());
    }
    assert!(
        joined.contains(result),
        "every character of the result must show across wrapped rows; screen:\n{}",
        snapshot.text()
    );
    assert!(
        !snapshot.text().contains('…'),
        "no row may carry the cut mark; screen:\n{}",
        snapshot.text()
    );
}

/// What:
/// Sends filler echo commands until the current prompt sits on the screen's bottom row,
/// and returns the snapshot with that prompt row and cursor.
/// `session` is borrowed mutably;
/// `shell_marker` is borrowed;
/// `wait_limit` is copied.
/// Why:
/// The bottom-row test must start with the prompt on the last screen row so inserting rows needs a scroll first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptOnBottomRow(session: ScreenSession, shellMarker: string, waitLimitMs: number): ScreenSnapshot {
///   const bottom = session.snapshot().rows.length - 1;
///   for (let attempt = 0; attempt < 20; attempt++) {
///     const token = `FILL-${attempt}`;
///     session.sendLine(`echo ${token}`);
///     const screen = session.waitForScreen('filler prompt', waitLimitMs, (s) => {
///       const promptRow = findPromptRow(s, shellMarker);
///       return s.rows.some((row) => row.includes(token)) && promptRow !== undefined && s.cursorRow === promptRow;
///     });
///     const promptRow = findPromptRow(screen, shellMarker)!;
///     if (promptRow === bottom && screen.cursorRow === bottom) return screen;
///   }
///   throw new Error('prompt never reached the bottom row');
/// }
/// ```
pub fn prompt_on_bottom_row(
    session: &mut ScreenSession,
    shell_marker: &str,
    wait_limit: std::time::Duration,
) -> ScreenSnapshot {
    // `session.snapshot()` reads the screen size before any filler command runs.
    let initial: ScreenSnapshot = session.snapshot();
    // `bottom_row` is the zero-based index of the screen's last row.
    let bottom_row: usize = initial.rows.len() - 1;
    // What:
    // `0..20` bounds the filler attempts so the helper can never loop forever.
    // Why:
    // Every echo adds lines above the next prompt, so a bounded few move the prompt to the bottom row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let attempt = 0; attempt < 20; attempt++) { ... }
    // ```
    for attempt in 0..20 {
        // `format!("echo FILL-{attempt}")` builds a command printing a unique marker line.
        let command: String = format!("echo FILL-{attempt}");
        // `format!("FILL-{attempt}")` is that marker the wait looks for.
        let token: String = format!("FILL-{attempt}");
        // `session.send_line(&command)` runs the filler command in the live shell.
        session.send_line(&command);
        // `session.wait_for_screen(...)` waits until the marker printed and the prompt returned with the cursor on it.
        let snapshot: ScreenSnapshot = session.wait_for_screen(
            "filler command output and prompt",
            wait_limit,
            |screen| {
                // `token_seen` asks whether this attempt's marker is on the screen.
                let token_seen: bool = screen.rows.iter().any(|row| return row.contains(&token));
                // `prompt_row` is the current prompt row, if painted.
                let prompt_row: Option<usize> = find_prompt_row(screen, shell_marker);
                // `cursor_on_prompt` checks the shell left the cursor on that prompt row.
                let cursor_on_prompt: bool =
                    prompt_row.is_some_and(|index| return screen.cursor_row == index);
                return token_seen && cursor_on_prompt;
            },
        );
        // `let Some(prompt_row)` binds the current prompt row.
        let Some(prompt_row) = find_prompt_row(&snapshot, shell_marker) else {
            continue;
        };
        // `if prompt_row == bottom_row && snapshot.cursor_row == bottom_row` reports when the prompt reached the bottom.
        if prompt_row == bottom_row && snapshot.cursor_row == bottom_row {
            return snapshot;
        }
    }
    // `panic!` reports the bounded loop ending without the prompt on the bottom row.
    panic!(
        "the prompt never reached the bottom row; screen:\n{}",
        session.snapshot().text()
    );
}
