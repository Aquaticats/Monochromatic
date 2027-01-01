//! What:
//! Asks on the terminal which line to run.
//! Why:
//! The program keeps the terminal until the person has decided,
//! so no shell has to remember that a line is waiting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function openTerminal(): Terminal; // throws when there is none
//! function ask(terminal: Terminal, question: Question, typed: CursorInText | undefined, shell: Shell): Decision;
//! ```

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
use crate::answering_the_shell_and_the_person::fitting_text_into_rows::ClearedLine;

/// What:
/// The typed text and how many of its characters are in front of the cursor.
/// Why:
/// fish leaves the cursor where it is,
/// and the question has to find the end of the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CursorInText } from './fitting_text_into_rows.ts';
/// ```
use crate::answering_the_shell_and_the_person::fitting_text_into_rows::CursorInText;

/// What:
/// How many rows of the typed text are below the cursor.
/// Why:
/// These rows belong to the shell,
/// so the question starts behind them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rowsBehindCursor } from './fitting_text_into_rows.ts';
/// ```
use crate::answering_the_shell_and_the_person::fitting_text_into_rows::rows_behind_cursor;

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
/// Whether Ctrl+C is anywhere in some bytes.
/// Why:
/// It can be pressed while the terminal is asked for its cursor,
/// and it must not get lost there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { holdsCtrlC } from './keys_in_the_newer_encodings.ts';
/// ```
use crate::answering_the_shell_and_the_person::keys_in_the_newer_encodings::holds_ctrl_c;

/// What:
/// The terminal while a question is on it.
/// Why:
/// The question is drawn on it and its settings are put back after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Terminal, openTerminal, writeTo } from './the_terminal_while_the_question_is_on_it.ts';
/// ```
pub use crate::answering_the_shell_and_the_person::the_terminal_while_the_question_is_on_it::{
    Terminal,
    open_terminal,
};

/// What:
/// Writes a text to the terminal at once.
/// Why:
/// Half a question on the screen would flicker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeTo } from './the_terminal_while_the_question_is_on_it.ts';
/// ```
use crate::answering_the_shell_and_the_person::the_terminal_while_the_question_is_on_it::write_to;

/// What:
/// Draws the prompt and the typed text where the shell has cleared them,
/// and draws the question below it.
/// Why:
/// The person chooses among the lines drawn there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { draw, drawClearedLine, screenSize } from './drawing_the_question_on_the_terminal.ts';
/// ```
use crate::answering_the_shell_and_the_person::drawing_the_question_on_the_terminal::{
    draw,
    draw_cleared_line,
    screen_size,
};

/// What:
/// Waits for a key and reads its bytes.
/// Why:
/// The key answers the question,
/// and what was typed ahead is lost before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasInput, readKey } from './reading_a_key_from_the_terminal.ts';
/// ```
use crate::answering_the_shell_and_the_person::reading_a_key_from_the_terminal::{
    has_input,
    read_key,
};

/// What:
/// Asks the terminal in which column the cursor stands.
/// Why:
/// How much of a text is below the cursor depends on how wide the prompt is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { columnOfCursor } from './asking_the_terminal_where_the_cursor_is.ts';
/// ```
use crate::answering_the_shell_and_the_person::asking_the_terminal_where_the_cursor_is::column_of_cursor;

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// Pasted texts are marked by the terminal,
/// and fish switches that off while a program runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names.ts';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// What the person wants.
/// The number is the place of the line among the choices.
/// Why:
/// The caller knows the lines,
/// so a place is enough.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    /// Run this line.
    Run(
        /// Its place among the choices.
        usize,
    ),
    /// Put this line back at the prompt.
    Edit(
        /// Its place among the choices.
        usize,
    ),
    /// Forget the line.
    Drop,
}

/// What:
/// Asks and waits for the answer.
/// `typed` is the text at the prompt with the place of its cursor,
/// or `None` when the cursor is at its end.
/// `cleared` is the line at the prompt when the shell has taken it off the screen.
/// Why:
/// Every key counts as soon as the question stands,
/// because a person who knows the answer should not have to wait.
/// It fails when the terminal can no longer be read or written,
/// and then nobody has agreed to anything.
pub fn ask(
    terminal: &mut Terminal,
    question: &Question,
    typed: Option<&CursorInText>,
    cleared: Option<&ClearedLine>,
    shell: Shell,
) -> Result<Decision, String> {
    // fish lets the terminal mark pasted texts only while it reads keys itself.
    // bash and zsh leave that on,
    // and they would miss it if it was off afterwards.
    if shell == Shell::Fish {
        terminal.marks_pastes = true;
        write_to(terminal, "\x1b[?2004h")?;
    }
    let mut early: Vec<u8> = Vec::new();
    if let Some(text) = typed {
        let column: Option<usize> = column_of_cursor(terminal, &mut early)?;
        terminal.rows_below = rows_behind_cursor(text, column, screen_size(terminal)?.columns);
    }
    // What was typed until now was meant for something else.
    // It is read key by key,
    // so that a pasted text goes as a whole even when its end is still on its way.
    // 3 is Ctrl+C,
    // which means the same before and after the question,
    // and nothing at all means that the connection to the terminal is gone.
    let mut is_dropped: bool = holds_ctrl_c(&early);
    while !is_dropped && has_input(terminal, 0)? {
        let key: Vec<u8> = read_key(terminal)?;
        is_dropped = key.is_empty() || key == b"\x03";
        early.extend(key);
    }
    if is_dropped {
        return Ok(Decision::Drop);
    }
    if let Some(line) = cleared {
        draw_cleared_line(terminal, line)?;
    }
    let mut shown: Question = question.clone();
    // Lines that were typed ahead are lost,
    // and without a word the person would wait for what they do.
    if early.iter().any(|key| return !b"\r\n".contains(key)) {
        shown.messages.push(String::from(
            "before-enter: what you typed before this question was thrown away",
        ));
    }
    let mut marked: usize = 0;
    loop {
        draw(terminal, &shown, marked)?;
        match read_key(terminal)?.as_slice() {
            // The first one means that the connection to the terminal is gone,
            // and the others are Ctrl+C,
            // Ctrl+D and Escape.
            [] | b"\x03" | b"\x04" | b"\x1b" | b"\x1b\x1b" => return Ok(Decision::Drop),
            // The last one is Enter on the number pad.
            b"\r" | b"\n" | b"\x1bOM" => return Ok(Decision::Run(marked)),
            b"\t" => return Ok(Decision::Edit(marked)),
            b"\x1b[A" | b"\x1bOA" => marked = marked.saturating_sub(1),
            b"\x1b[B" | b"\x1bOB" => marked = (marked + 1).min(question.choices.len() - 1),
            [digit] => {
                let key: char = char::from(*digit);
                // What:
                // `position` gives the place of the first entry the small function says yes to.
                // Why:
                // A key that stands beside no line does nothing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const place = question.choices.findIndex((choice) => choice.number === key);
                // ```
                let place: Option<usize> = question
                    .choices
                    .iter()
                    .position(|choice| return choice.number == Some(key));
                if let Some(found) = place {
                    return Ok(Decision::Run(found));
                }
            }
            // Any other key and a pasted text are no answer.
            _ => {}
        }
    }
}
