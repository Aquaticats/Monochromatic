//! What:
//! Asks the terminal in which column the cursor stands.
//! Why:
//! How much of a text is below the cursor depends on how wide the prompt is,
//! and nobody else can tell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function columnOfCursor(terminal: Terminal, early: Uint8Array): number | undefined;
//! function cursorReport(input: Uint8Array): [number, number] | undefined;
//! ```

/// What:
/// Wait for a key and read the bytes that came.
/// Why:
/// Keys typed ahead can come while the answer of the terminal is still on its way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasInput, readUpTo } from './reading_a_key_from_the_terminal.ts';
/// ```
use crate::answering_the_shell_and_the_person::reading_a_key_from_the_terminal::{
    has_input,
    read_up_to,
};

/// What:
/// The terminal while a question is on it.
/// Why:
/// The answer of the terminal is read from its open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Terminal, writeTo } from './the_terminal_while_the_question_is_on_it.ts';
/// ```
use crate::answering_the_shell_and_the_person::the_terminal_while_the_question_is_on_it::{
    Terminal,
    write_to,
};

/// What:
/// How long a terminal may take to say where its cursor is,
/// in billionths of a second.
/// Why:
/// Terminals answer at once,
/// and this only ends the waiting for one that never does.
const ANSWER_OF_TERMINAL: i64 = 200_000_000;

/// What:
/// Asks the terminal in which column the cursor stands,
/// counted from 0.
/// It gives `None` when no answer comes,
/// and puts what was typed before the answer into `early`.
/// Why:
/// How much of a text is below the cursor depends on how wide the prompt is,
/// and nobody else can tell.
pub(crate) fn column_of_cursor(
    terminal: &mut Terminal,
    early: &mut Vec<u8>,
) -> Result<Option<usize>, String> {
    write_to(terminal, "\x1b[6n")?;
    while has_input(terminal, ANSWER_OF_TERMINAL)? {
        let more: Vec<u8> = read_up_to(terminal, 1)?;
        if more.is_empty() {
            return Ok(None);
        }
        early.extend(more);
        if early.ends_with(b"R")
            && let Some((start, column)) = cursor_report(early)
        {
            early.truncate(start);
            return Ok(Some(column));
        }
    }
    return Ok(None);
}

/// What:
/// Finds the answer of a terminal at the end of what came in,
/// which looks like `ESC [ 12 ; 34 R`.
/// It gives where the answer starts and the column in it,
/// counted from 0.
/// Why:
/// Keys that were typed ahead can stand in front of it.
fn cursor_report(input: &[u8]) -> Option<(usize, usize)> {
    // What:
    // `rposition` gives the last place where the small function says yes.
    // `from_utf8` makes a text of bytes and `ok` turns a failure into `None`.
    // Why:
    // The question marks end the function when a piece is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = /\x1b\[\d+;(\d+)R$/.exec(input);
    // ```
    let start: usize = input.iter().rposition(|byte| return *byte == 0x1b)?;
    let report: &str = std::str::from_utf8(&input[start..]).ok()?;
    let place: &str = report.strip_prefix("\x1b[")?.strip_suffix('R')?;
    let (_, column) = place.split_once(';')?;
    return Some((start, column.parse::<usize>().ok()?.checked_sub(1)?));
}
