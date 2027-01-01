//! What:
//! Draws the question and the typed line on the terminal.
//! Why:
//! The shell believes that the cursor has not moved,
//! and the question has to be laid out for the size the terminal has.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function screenSize(terminal: Terminal): ScreenSize;
//! function drawClearedLine(terminal: Terminal, line: ClearedLine): void;
//! function draw(terminal: Terminal, question: Question, marked: number): void;
//! ```

/// Import the function that tells the size of a terminal.
/// What:
/// `tcgetwinsize` gives the rows and columns that are visible right now.
/// Why:
/// The question must not be taller than the screen,
/// or its first rows would be gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { rows } = process.stdout;
/// ```
use rustix::termios::tcgetwinsize;

/// What:
/// The line at the prompt after the shell has cleared it,
/// and a function that lays it out again.
/// Why:
/// bash takes the line off the screen before it calls its hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClearedLine, rowsOfClearedLine } from './fitting_text_into_rows.ts';
/// ```
use crate::answering_the_shell_and_the_person::fitting_text_into_rows::{
    ClearedLine,
    rows_of_cleared_line,
};

/// What:
/// Everything the question shows:
/// the messages and the lines to choose from.
/// Why:
/// This is what is asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Question } from './laying_out_the_question.ts';
/// ```
use crate::answering_the_shell_and_the_person::laying_out_the_question::Question;

/// What:
/// How many rows and columns a terminal has.
/// Why:
/// The question is laid out for the size the terminal has at that moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenSize } from './laying_out_the_question.ts';
/// ```
use crate::answering_the_shell_and_the_person::laying_out_the_question::ScreenSize;

/// What:
/// The question as rows of text.
/// Why:
/// The rows are drawn again after each arrow key,
/// because another line is marked then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { questionRows } from './laying_out_the_question.ts';
/// ```
use crate::answering_the_shell_and_the_person::laying_out_the_question::question_rows;

/// What:
/// The terminal while a question is on it.
/// Why:
/// The rows of the question are drawn into its open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Terminal, down, writeTo } from './the_terminal_while_the_question_is_on_it.ts';
/// ```
use crate::answering_the_shell_and_the_person::the_terminal_while_the_question_is_on_it::{
    Terminal,
    down,
    write_to,
};

/// What:
/// The size of a terminal that does not tell its own.
/// Why:
/// It is what programs have assumed since the terminals that were built that way,
/// and the question is at least drawn then.
const USUAL_SIZE: ScreenSize = ScreenSize {
    rows: 24,
    columns: 80,
};

/// What:
/// Draws the prompt and the typed text where the shell has cleared them,
/// and remembers how far down that went.
/// Why:
/// The question is about this line,
/// and without it a person sees a blank row in its place.
pub(crate) fn draw_cleared_line(
    terminal: &mut Terminal,
    line: &ClearedLine,
) -> Result<(), String> {
    let (text, rows) = rows_of_cleared_line(line, screen_size(terminal)?.columns);
    terminal.rows_above = Some(rows - 1);
    return write_to(terminal, &format!("\r{text}"));
}

/// What:
/// Draws the question below the typed text and goes back to where the cursor was.
/// Why:
/// The shell believes that the cursor has not moved.
/// The size is read each time,
/// because a window can change while the person thinks.
pub(crate) fn draw(
    terminal: &mut Terminal,
    question: &Question,
    marked: usize,
) -> Result<(), String> {
    let rows: Vec<String> = question_rows(question, marked, screen_size(terminal)?);
    // At the bottom of the screen the rows above have to move up first.
    // `ESC D` goes down one row and keeps the column,
    // and it moves everything up when there is no row left.
    let needed: usize = rows.len() + terminal.rows_below;
    let room: String = "\x1bD".repeat(needed);
    let end_of_text: String = down(terminal.rows_below);
    // `?25l` hides the cursor,
    // which would seem to wait in the typed line.
    // `?7l` cuts a row at the edge that is wider than expected,
    // so that each row stays a single one.
    // `7` remembers the place of the cursor,
    // `J` clears everything from here on,
    // and `8` goes back to the place.
    return write_to(
        terminal,
        &format!(
            "{room}\x1b[{needed}A\x1b[?25l\x1b[?7l\x1b7{end_of_text}\r\n\x1b[J{}\x1b8",
            rows.join("\r\n")
        ),
    );
}

/// What:
/// Reads how much the terminal can show.
/// Why:
/// Some programs that stand in for a terminal give 0 for both.
pub(crate) fn screen_size(terminal: &Terminal) -> Result<ScreenSize, String> {
    let size = tcgetwinsize(&terminal.file)
        .map_err(|error| return format!("cannot read the size of the terminal: {error}"))?;
    if size.ws_row == 0 || size.ws_col == 0 {
        return Ok(USUAL_SIZE);
    }
    return Ok(ScreenSize {
        rows: usize::from(size.ws_row),
        columns: usize::from(size.ws_col),
    });
}
