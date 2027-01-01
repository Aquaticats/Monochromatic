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

/// Import the open file.
/// What:
/// `File` is an open file,
/// and on Unix a terminal is one too.
/// It is closed when the value goes out of use.
/// Why:
/// The terminal is read and written through the same open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;

/// Import the way to open a file for reading and writing.
/// What:
/// `OpenOptions` collects what the file is opened for.
/// `File::open` alone can only read.
/// Why:
/// The question is written to the terminal and the answer is read from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// const terminal = openSync('/dev/tty', 'r+');
/// ```
use std::fs::OpenOptions;

/// Import the kinds of errors.
/// What:
/// `ErrorKind` says in words what went wrong,
/// where an error of the system itself has only a number.
/// Why:
/// A signal that interrupts the waiting must not end the question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { constants } from 'node:os';
/// ```
use std::io::ErrorKind;

/// Import the methods for reading.
/// What:
/// `Read` is a trait,
/// which is close to a TS interface:
/// files,
/// terminals and standard input all offer its methods.
/// Rust lets you call the methods of a trait only where the trait is imported.
/// Why:
/// Keys are read from the terminal like bytes from a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// const typed = readFileSync(0, 'utf8'); // 0 is standard input
/// ```
use std::io::Read;

/// Import the methods for writing.
/// What:
/// `Write` is a trait,
/// which is close to a TS interface:
/// files,
/// terminals and standard output all offer its methods.
/// Rust lets you call the methods of a trait only where the trait is imported.
/// Why:
/// The rows of the question are written to the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// process.stdout.write(text);
/// ```
use std::io::Write;

/// Import what `poll` waits for.
/// What:
/// `PollFd` names one open file and what should happen to it.
/// Why:
/// The terminal is the only thing this program ever waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: the stream itself is passed around in Node.
/// ```
use rustix::event::PollFd;

/// Import the names of what can happen to a file.
/// What:
/// `PollFlags` holds names such as `IN` for "there is something to read".
/// Why:
/// Only a pressed key is of interest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has events with names instead.
/// terminal.once('readable', onKey);
/// ```
use rustix::event::PollFlags;

/// Import the length of time that the system understands.
/// What:
/// `Timespec` is a length of time in seconds and billionths of a second.
/// Its sibling `Duration` is the one Rust programs use among themselves.
/// Why:
/// Both waiting times are given in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain number of milliseconds in TS.
/// ```
use rustix::event::Timespec;

/// Import the function that waits for input.
/// What:
/// `poll` waits until something can be read or a time is over,
/// whichever comes first.
/// A plain read has no such limit.
/// Why:
/// Keys typed ahead are thrown away until none has come for a while,
/// and a plain read would wait forever for the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { setTimeout } from 'node:timers/promises';
/// await Promise.race([once(terminal, 'readable'), setTimeout(limit)]);
/// ```
use rustix::event::poll;

/// Import the way to try a call again.
/// What:
/// `retry_on_intr` calls the small function it is given until no signal interrupts it.
/// `rustix` is the library that reaches the functions of the system without unsafe code.
/// Why:
/// A signal that interrupts the waiting must not end the question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node.js does this by itself.
/// ```
use rustix::io::retry_on_intr;

/// Import when new settings count.
/// What:
/// `OptionalActions` says whether changed settings of a terminal count at once,
/// after everything printed has been shown,
/// or together with throwing away what was typed.
/// Why:
/// The settings change only after the question has been taken off the screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node decides this by itself.
/// process.stdin.setRawMode(true);
/// ```
use rustix::termios::OptionalActions;

/// Import the settings of a terminal.
/// What:
/// `rustix` is the Rust library that calls the system itself instead of going through the C library,
/// with types that rule out most mistakes.
/// `Termios` is the set of switches of a terminal:
/// whether it shows what is typed,
/// and whether a program gets keys at once or a whole line after Enter.
/// Why:
/// The settings the shell had are kept in this form until they are put back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No import: in Node this is one switch on the input stream.
/// process.stdin.setRawMode(true);
/// ```
use rustix::termios::Termios;

/// Import the function that reads the settings of a terminal.
/// What:
/// `tcgetattr` is the name Unix has given it,
/// short for "terminal control,
/// get attributes".
/// Why:
/// The shell gets its terminal back exactly as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node remembers the settings by itself.
/// const wasRaw = process.stdin.isRaw;
/// ```
use rustix::termios::tcgetattr;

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

/// Import the function that changes the settings of a terminal.
/// What:
/// `tcsetattr` is the counterpart of `tcgetattr`.
/// Why:
/// A single key has to answer,
/// without an Enter behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdin.setRawMode(wasRaw);
/// ```
use rustix::termios::tcsetattr;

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
/// The bytes that a key sends in the classic encoding.
/// Why:
/// A terminal can send Escape and Ctrl+C in other forms,
/// and they have to count like the usual ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { classicForm } from './keys_in_the_newer_encodings.ts';
/// ```
use crate::answering_the_shell_and_the_person::keys_in_the_newer_encodings::classic_form;

/// What:
/// Whether the last key in some bytes is Ctrl+C.
/// Why:
/// It is the way out of a pasted text whose end never comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endsWithCtrlC } from './keys_in_the_newer_encodings.ts';
/// ```
use crate::answering_the_shell_and_the_person::keys_in_the_newer_encodings::ends_with_ctrl_c;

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
/// How long a terminal may take to say where its cursor is,
/// in billionths of a second.
/// Why:
/// Terminals answer at once,
/// and this only ends the waiting for one that never does.
const ANSWER_OF_TERMINAL: i64 = 200_000_000;

/// What:
/// How long the rest of a key may take after Escape,
/// in billionths of a second.
/// Why:
/// An arrow key sends Escape and two more characters,
/// and Escape alone drops the line,
/// so there is no other way to tell them apart.
/// No other key waits for anything.
const REST_OF_A_KEY: i64 = 50_000_000;

/// What:
/// How long the rest of a key may take after `ESC [` or `ESC O`,
/// in billionths of a second.
/// Why:
/// Nothing but a longer key begins like that,
/// so a slow connection gets all the time it needs.
/// The numbers in the rest must never be taken for an answer.
const REST_OF_A_LONG_KEY: i64 = 1_000_000_000;

/// What:
/// What a terminal sends before and after a pasted text when it was asked to mark it.
/// Why:
/// A pasted text can hold digits and line ends,
/// and nobody means them as an answer.
const PASTE_BEGINS: &[u8] = b"\x1b[200~";

/// The other end of a pasted text.
const PASTE_ENDS: &[u8] = b"\x1b[201~";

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
/// The terminal while a question is on it.
/// Why:
/// Whatever was changed has to be put back,
/// also when the program ends in an unexpected way,
/// because the shell goes on using the same terminal.
pub struct Terminal {
    /// The open terminal.
    file: File,
    /// The settings the shell had.
    before: Termios,
    /// How many rows of the typed text are below the cursor.
    /// The question starts behind them.
    rows_below: usize,
    /// Whether this program asked the terminal to mark pasted texts.
    marks_pastes: bool,
    /// How many rows the cursor is below the start of a line that this program drew,
    /// or `None` when the shell drew the line itself.
    rows_above: Option<usize>,
}

/// What:
/// Rust calls `drop` when a value goes out of use.
/// Why:
/// That happens on every way out of `ask`,
/// so none of them can forget it.
impl Drop for Terminal {
    /// What:
    /// Takes the question off the screen and puts the settings back.
    /// Why:
    /// The cursor is where the shell left it,
    /// so the shell does not notice that something was drawn.
    /// A failure is ignored because nothing else can be done here.
    fn drop(&mut self) {
        // `7` remembers the place of the cursor and `8` goes back to it,
        // `J` clears everything from the next row on,
        // `?7h` lets long rows go on in the next one again,
        // and `?25h` shows the cursor.
        let end_of_text: String = down(self.rows_below);
        let _ = self
            .file
            .write_all(format!("\x1b7{end_of_text}\r\n\x1b[J\x1b8\x1b[?7h\x1b[?25h").as_bytes());
        if self.marks_pastes {
            let _ = self.file.write_all(b"\x1b[?2004l");
        }
        // The shell draws its line anew from here,
        // so the one that was drawn for the question goes.
        if let Some(rows) = self.rows_above {
            let _ = self
                .file
                .write_all(format!("{}\r\x1b[J", up(rows)).as_bytes());
        }
        let _ = self.file.flush();
        let _ = tcsetattr(&self.file, OptionalActions::Drain, &self.before);
    }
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

/// What:
/// Opens the terminal and makes it hand over each key at once.
/// Why:
/// Standard input is the typed line and standard output the answer for the hook,
/// so the question needs a way of its own.
/// `/dev/tty` is always the terminal a program was started from.
/// It fails when there is none,
/// and then nobody can be asked.
pub fn open_terminal() -> Result<Terminal, String> {
    let file: File = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .map_err(|error| return format!("cannot open the terminal: {error}"))?;
    let before: Termios = tcgetattr(&file)
        .map_err(|error| return format!("cannot read the settings of the terminal: {error}"))?;
    let mut raw: Termios = before.clone();
    raw.make_raw();
    let terminal: Terminal = Terminal {
        file,
        before,
        rows_below: 0,
        marks_pastes: false,
        rows_above: None,
    };
    tcsetattr(&terminal.file, OptionalActions::Now, &raw)
        .map_err(|error| return format!("cannot change the settings of the terminal: {error}"))?;
    return Ok(terminal);
}

/// What:
/// Draws the prompt and the typed text where the shell has cleared them,
/// and remembers how far down that went.
/// Why:
/// The question is about this line,
/// and without it a person sees a blank row in its place.
fn draw_cleared_line(
    terminal: &mut Terminal,
    line: &ClearedLine,
) -> Result<(), String> {
    let (text, rows) = rows_of_cleared_line(line, screen_size(terminal)?.columns);
    terminal.rows_above = Some(rows - 1);
    return write_to(terminal, &format!("\r{text}"));
}

/// What:
/// The sequence that moves the cursor up,
/// or nothing for no rows.
/// Why:
/// A terminal reads 0 as 1 here.
fn up(rows: usize) -> String {
    if rows == 0 {
        return String::new();
    }
    return format!("\x1b[{rows}A");
}

/// What:
/// The code that moves the cursor down by some rows,
/// or nothing for none.
/// Why:
/// A terminal takes 0 in this code for 1.
fn down(rows: usize) -> String {
    if rows == 0 {
        return String::new();
    }
    return format!("\x1b[{rows}B");
}

/// What:
/// Draws the question below the typed text and goes back to where the cursor was.
/// Why:
/// The shell believes that the cursor has not moved.
/// The size is read each time,
/// because a window can change while the person thinks.
fn draw(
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
fn screen_size(terminal: &Terminal) -> Result<ScreenSize, String> {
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

/// What:
/// Asks the terminal in which column the cursor stands,
/// counted from 0.
/// It gives `None` when no answer comes,
/// and puts what was typed before the answer into `early`.
/// Why:
/// How much of a text is below the cursor depends on how wide the prompt is,
/// and nobody else can tell.
fn column_of_cursor(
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

/// What:
/// Writes a text to the terminal at once.
/// Why:
/// Half a question on the screen would flicker.
fn write_to(
    terminal: &mut Terminal,
    text: &str,
) -> Result<(), String> {
    return terminal
        .file
        .write_all(text.as_bytes())
        .and_then(|()| return terminal.file.flush())
        .map_err(|error| return format!("cannot write to the terminal: {error}"));
}

/// What:
/// Waits for a key and gives its bytes in the classic encoding.
/// A pasted text counts as one key,
/// and nothing at all means that the connection to the terminal is gone.
/// Why:
/// A fast person presses the next key before the last one has been dealt with.
/// Reading a single byte at a time keeps the keys apart
/// and leaves what is typed after the answer to the shell.
fn read_key(terminal: &mut Terminal) -> Result<Vec<u8>, String> {
    let mut key: Vec<u8> = Vec::new();
    loop {
        let byte: Vec<u8> = read_up_to(terminal, 1)?;
        if byte.is_empty() {
            return Ok(byte);
        }
        // Enter,
        // Ctrl+C and their like are never inside a longer key,
        // so whatever began before them is not one.
        if key.len() > 1 && !key.starts_with(PASTE_BEGINS) && byte[0] < 0x20 {
            key.clear();
        }
        key.extend(byte);
        if key.starts_with(PASTE_BEGINS) {
            if key.ends_with(PASTE_ENDS) {
                return Ok(key);
            }
            // A pasted text can hold the character of Ctrl+C,
            // and then more follows at once.
            // Nothing follows when the person pressed it because the end never came.
            if ends_with_ctrl_c(&key) && !has_input(terminal, REST_OF_A_KEY)? {
                return Ok(vec![3]);
            }
            continue;
        }
        let limit: i64 = if key == b"\x1b" {
            REST_OF_A_KEY
        } else {
            REST_OF_A_LONG_KEY
        };
        if is_whole_key(&key) || !has_input(terminal, limit)? {
            return Ok(classic_form(&key));
        }
    }
}

/// What:
/// Whether these bytes are all of a key.
/// Why:
/// Keys without a character of their own send several bytes that begin with Escape.
/// After `ESC [` come numbers and signs,
/// and the first letter or `~` is the end.
/// After `ESC O` comes a single letter,
/// and any other character after Escape was pressed together with Alt.
fn is_whole_key(key: &[u8]) -> bool {
    return match key {
        [0x1b] | [0x1b, b'[' | b'O'] => false,
        [0x1b, b'[', .., last] => (0x40..=0x7e).contains(last),
        _ => true,
    };
}

/// What:
/// Waits until something was typed and gives at most `limit` bytes of it.
/// Why:
/// What is not read here stays for whoever reads next.
fn read_up_to(
    terminal: &mut Terminal,
    limit: usize,
) -> Result<Vec<u8>, String> {
    let mut buffer: Vec<u8> = vec![0; limit];
    loop {
        // What:
        // `match` picks the first line that fits,
        // and `if` adds a condition to one.
        // Why:
        // A signal can end the waiting although nothing was typed,
        // and that is no reason to stop asking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return readSync(fd, limit); } catch (error) { if (error.code !== 'EINTR') throw error; }
        // ```
        match terminal.file.read(&mut buffer) {
            Ok(count) => {
                buffer.truncate(count);
                return Ok(buffer);
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(format!("cannot read from the terminal: {error}")),
        }
    }
}

/// What:
/// Whether something is typed within a time,
/// given in billionths of a second.
/// Why:
/// Reading alone would wait until the next key.
fn has_input(
    terminal: &Terminal,
    nanoseconds: i64,
) -> Result<bool, String> {
    let mut waiting: [PollFd; 1] = [PollFd::new(&terminal.file, PollFlags::IN)];
    let limit: Timespec = Timespec {
        tv_sec: nanoseconds / 1_000_000_000,
        tv_nsec: nanoseconds % 1_000_000_000,
    };
    let ready: usize = retry_on_intr(|| return poll(&mut waiting, Some(&limit)))
        .map_err(|error| return format!("cannot wait for the terminal: {error}"))?;
    return Ok(ready > 0);
}
