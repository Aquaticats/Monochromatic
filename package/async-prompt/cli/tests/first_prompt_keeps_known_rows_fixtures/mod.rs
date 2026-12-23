//! What:
//! Shared screen assertions for the first prompt in a folder with no remembered row count:
//! the row of segments known at once sits directly above the shell-and-character row,
//! the character row is not cut,
//! and typing lands on the character row.
//! Why:
//! Both bash and PowerShell on Linux paint reserved rows,
//! so the owner's first-prompt case must read the same on both shells' screens.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/first-prompt-keeps-known-rows-fixtures/mod.ts
//! const TYPED_TEXT = 'ls';
//! function waitForTypedCharacterRow(session: ScreenSession, promptMarker: string, folderName: string, waitLimit: Duration): ScreenSnapshot;
//! ```

/// Import the time span type.
/// What:
/// `Duration` is a span of time used as the deadline of each screen wait.
/// Why:
/// Every wait in these tests has a fixed deadline so a broken prompt fails with its screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: setTimeout uses milliseconds.
/// ```
use std::time::Duration;

/// Import the cut mark constant.
/// What:
/// `ELLIPSIS` is the `…` character the layout puts on the last row when it cuts rows.
/// Why:
/// The first prompt must show every known row,
/// so neither its segment row nor its character row may carry the cut mark.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ELLIPSIS } from '@monochromatic-dev/async-prompt/laying_out_the_lines/what_the_layout_takes_and_gives';
/// ```
use async_prompt::laying_out_the_lines::what_the_layout_takes_and_gives::ELLIPSIS;

/// Import the screen session and snapshot types.
/// What:
/// `ScreenSession` sends keys into the shell and reads its emulated screen,
/// and `ScreenSnapshot` holds one screen's rows and cursor.
/// Why:
/// The assertions type into the real shell and inspect the rows a person sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenSession, ScreenSnapshot } from '../screen_reading_fixtures/mod.ts';
/// ```
use crate::screen_reading_fixtures::{
    ScreenSession,
    ScreenSnapshot,
};

/// What:
/// The text every first-prompt test types onto the prompt line.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned).
/// Why:
/// The owner's report typed `ls` after the missing prompt row,
/// so the same text shows whether it lands on the character row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TYPED_TEXT: string = 'ls';
/// ```
const TYPED_TEXT: &str = "ls";

/// What:
/// The prompt character both bash and PowerShell draw at the start of their typing row.
/// `char` is one Unicode character (siblings:
/// `u8`,
/// one byte;
/// `&str`,
/// borrowed text).
/// Why:
/// Finding this character beside the shell marker finds the row where typing belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROMPT_CHARACTER: string = '❯';
/// ```
const PROMPT_CHARACTER: char = '❯';

/// What:
/// Returns the index of the prompt row whose row above holds `folder_name` and which shows the shell marker and prompt character.
/// `snapshot` is borrowed;
/// `prompt_marker` and `folder_name` are borrowed text;
/// `Option<usize>` is the row index or nothing.
/// Why:
/// An older prompt in another folder can stay on the screen after `cd`,
/// so tests find the character row by the folder shown directly above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function promptRowInFolder(snapshot: ScreenSnapshot, promptMarker: string, folderName: string): number | undefined {
///   const index = snapshot.rows.findIndex((row, place) => place > 0
///     && row.includes(promptMarker) && row.includes(PROMPT_CHARACTER)
///     && snapshot.rows[place - 1].includes(folderName));
///   return index === -1 ? undefined : index;
/// }
/// ```
fn prompt_row_in_folder(
    snapshot: &ScreenSnapshot,
    prompt_marker: &str,
    folder_name: &str,
) -> Option<usize> {
    // `enumerate` gives each borrowed screen row its zero-based index.
    // `position` returns the first index whose row and the row above it match the folder.
    // Why:
    // Only the current prompt in the named folder has that folder on the row above its character row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = snapshot.rows.findIndex((row, place) => place > 0 && ...);
    // ```
    return snapshot.rows.iter().enumerate().position(|(place, row)| {
        // `place == 0` asks whether no row stands above this candidate.
        // Why:
        // The first screen row has no row above it to compare.
        if place == 0 {
            return false;
        }
        // `snapshot.rows.get(place - 1)` borrows the row directly above this candidate.
        // `is_some_and(|above| ...)` asks whether it holds the folder name.
        // Why:
        // The folder row above the character row identifies which prompt belongs to that folder.
        let folder_above: bool = snapshot
            .rows
            .get(place - 1)
            .is_some_and(|above| return above.contains(folder_name));
        // `row.contains(prompt_marker) && row.contains(PROMPT_CHARACTER)` asks for both prompt marks on this row.
        // Why:
        // Only a shell's character row holds both its marker and the prompt character.
        let prompt_marks: bool = row.contains(prompt_marker) && row.contains(PROMPT_CHARACTER);
        // `return folder_above && prompt_marks;` tells `position` whether this is the wanted row.
        // Why:
        // The first matching row is this prompt's character row in the named folder.
        return folder_above && prompt_marks;
    });
}

/// What:
/// Types the first-prompt test text and waits until it lands on a character row directly under the folder row.
/// `session` is borrowed mutably;
/// `prompt_marker` and `folder_name` are borrowed;
/// `wait_limit` is copied;
/// the returned snapshot owns the matching screen rows and cursor.
/// Why:
/// The owner's case had no character row and typing followed the cut first row;
/// this wait fails with that screen when the first prompt does not keep every known row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForFirstPromptWithTyping(session: ScreenSession, promptMarker: string, folderName: string, waitLimit: Duration): ScreenSnapshot {
///   session.send(TYPED_TEXT);
///   return session.waitForScreen('first prompt on its character row', waitLimit, (screen) => {
///     const promptRow = promptRowOf(screen, promptMarker);
///     if (promptRow === undefined) return false;
///     const folderRow = screen.rows[promptRow - 1];
///     return folderRow?.includes(folderName) === true
///       && screen.rows[promptRow].includes(TYPED_TEXT)
///       && screen.cursorRow === promptRow
///       && !screen.rows[promptRow].includes(ELLIPSIS)
///       && !folderRow.includes(ELLIPSIS);
///   });
/// }
/// ```
pub fn wait_for_first_prompt_with_typing(
    session: &mut ScreenSession,
    prompt_marker: &str,
    folder_name: &str,
    wait_limit: Duration,
) -> ScreenSnapshot {
    // `session.send(TYPED_TEXT)` writes the typed text without Enter, as a person typing at the prompt does.
    // Why:
    // The owner's case showed the typed text after the cut row instead of on the character row.
    session.send(TYPED_TEXT);
    // What:
    // `session.wait_for_screen(...)` waits until the closure returns true, then gives the matching snapshot.
    // Why:
    // The second row may be painted after the first row, so the test waits for the whole first prompt frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = session.waitForScreen(...);
    // ```
    let snapshot: ScreenSnapshot = session.wait_for_screen(
        "first prompt shows its character row with typing",
        wait_limit,
        |screen| {
            // `prompt_row_in_folder(screen, prompt_marker, folder_name)` finds this folder's prompt row or gives nothing.
            // `let Some(prompt_row) = ... else { return false; }` stops waiting on a screen without one.
            // Why:
            // The owner's broken screen has only the cut segment row and no shell marker row in this folder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const promptRow = promptRowInFolder(screen, promptMarker, folderName);
            // if (promptRow === undefined) return false;
            // ```
            let Some(prompt_row) = prompt_row_in_folder(screen, prompt_marker, folder_name) else {
                return false;
            };
            // `checked_sub(1)` gives the row directly above the character row, or `None` when it is the top row.
            // `and_then(|index| screen.rows.get(index))` borrows that row, or `None` when absent.
            // Why:
            // The segments known at once sit on the row directly above the row where typing belongs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const folderRow = promptRow > 0 ? screen.rows[promptRow - 1] : undefined;
            // ```
            let folder_row: Option<&String> = prompt_row
                .checked_sub(1)
                .and_then(|index| return screen.rows.get(index));
            // `is_some_and(|row| ...)` checks the folder row exists and carries the folder name without the cut mark.
            // Why:
            // The first row must show the folder instead of ending in the cut mark the owner saw.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const folderRowMatches = folderRow?.includes(folderName) === true && !folderRow.includes(ELLIPSIS);
            // ```
            let folder_row_matches: bool = folder_row.is_some_and(|row| {
                return row.contains(folder_name) && !row.contains(ELLIPSIS);
            });
            // `screen.rows.get(prompt_row)` borrows the character row for its text checks.
            // `is_some_and(|row| ...)` asks whether that row carries the typed text and no cut mark.
            // Why:
            // Typing must appear on the character row, and the character row must not be cut with `…`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const characterRowMatches = screen.rows[promptRow]?.includes(TYPED_TEXT) === true && !screen.rows[promptRow].includes(ELLIPSIS);
            // ```
            let character_row_matches: bool = screen.rows.get(prompt_row).is_some_and(|row| {
                return row.contains(TYPED_TEXT) && !row.contains(ELLIPSIS);
            });
            // `screen.cursor_row == prompt_row` asks whether the shell placed the cursor on that same character row.
            // Why:
            // A person types wherever the cursor stands, so the cursor must be on the character row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const cursorOnCharacterRow = screen.cursorRow === promptRow;
            // ```
            let cursor_on_character_row: bool = screen.cursor_row == prompt_row;
            // `return ...;` hands the predicate's combined answer back to `wait_for_screen`.
            // Why:
            // All four conditions together are the first prompt the owner expects.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return folderRowMatches && characterRowMatches && cursorOnCharacterRow;
            // ```
            return folder_row_matches && character_row_matches && cursor_on_character_row;
        },
    );
    // `prompt_row_in_folder(&snapshot, prompt_marker, folder_name)` finds the row again on the matched snapshot.
    // `expect(...)` unwraps the row index or fails the test with its message.
    // Why:
    // The assertions below name the row by index to report exactly which row broke.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const promptRow = promptRowInFolder(snapshot, promptMarker, folderName)!;
    // ```
    let prompt_row: usize = prompt_row_in_folder(&snapshot, prompt_marker, folder_name)
        .expect("the first prompt must show its character row");
    // `prompt_row.checked_sub(1)` gives the row above it; `expect(...)` fails with a message when absent.
    // Why:
    // Every assertion below compares the character row with the folder row directly above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderRow = promptRow - 1;
    // ```
    let folder_row: usize = prompt_row
        .checked_sub(1)
        .expect("the character row needs a segment row above it");
    // `&snapshot.rows[prompt_row]` borrows the character row's text for the assertions.
    // Why:
    // The assertions check the typed text, shell marker, prompt character and cursor on this one row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characterRowText = snapshot.rows[promptRow];
    // ```
    let character_row_text: &String = &snapshot.rows[prompt_row];
    // `assert!` checks the folder row holds the folder and ends no cut mark, reporting the whole screen otherwise.
    // Why:
    // This names the first row's failure separately from the character row's failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(snapshot.rows[folderRow]).toContain(folderName);
    // expect(snapshot.rows[folderRow]).not.toContain(ELLIPSIS);
    // ```
    assert!(
        snapshot.rows[folder_row].contains(folder_name),
        "the row above the character row must hold the folder; screen:\n{}",
        snapshot.text()
    );
    assert!(
        !snapshot.rows[folder_row].contains(ELLIPSIS),
        "the first prompt must not cut the row known at once; screen:\n{}",
        snapshot.text()
    );
    // `assert!` checks the character row carries the shell marker and prompt character.
    // Why:
    // The owner's broken screen had no shell-and-character row at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(characterRowText).toContain(promptMarker);
    // expect(characterRowText).toContain(PROMPT_CHARACTER);
    // ```
    assert!(
        character_row_text.contains(prompt_marker) && character_row_text.contains(PROMPT_CHARACTER),
        "the character row must hold the shell marker and prompt character; screen:\n{}",
        snapshot.text()
    );
    // `assert!` checks the character row is not cut and holds the typed text.
    // Why:
    // Typing must land on the full character row, not after a cut first row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(characterRowText).not.toContain(ELLIPSIS);
    // expect(characterRowText).toContain(TYPED_TEXT);
    // ```
    assert!(
        !character_row_text.contains(ELLIPSIS),
        "the character row must not be cut with the cut mark; screen:\n{}",
        snapshot.text()
    );
    assert!(
        character_row_text.contains(TYPED_TEXT),
        "the typed text must sit on the character row; screen:\n{}",
        snapshot.text()
    );
    // What:
    // `assert_eq!(snapshot.cursor_row, prompt_row, ...)` checks the cursor sits on the character row.
    // Why:
    // Typing works on the row holding the cursor, so the cursor must be there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(snapshot.cursorRow).toBe(promptRow);
    // ```
    assert_eq!(
        snapshot.cursor_row,
        prompt_row,
        "the cursor must sit on the character row; screen:\n{}",
        snapshot.text()
    );
    // What:
    // `character_row_text.chars().count()` counts visible characters in the row text, excluding trailing blank cells.
    // `assert_eq!(snapshot.cursor_column, ..., ...)` checks the cursor stands right after the typed text.
    // Why:
    // The cursor column proves the cell after the last typed character is the one the shell will expand typing at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(snapshot.cursorColumn).toBe([...characterRowText].length);
    // ```
    let row_character_count: usize = character_row_text.chars().count();
    assert_eq!(
        snapshot.cursor_column,
        row_character_count,
        "the cursor must sit after the typed text on the character row; screen:\n{}",
        snapshot.text()
    );
    // `return snapshot;` hands the checked screen back for the test to finish cleaning up.
    // Why:
    // The caller may inspect the snapshot further or remove the typed line before the next scenario.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return snapshot;
    // ```
    return snapshot;
}
