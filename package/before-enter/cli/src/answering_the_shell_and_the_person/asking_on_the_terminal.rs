//! What:
//! Asks on the terminal which line to run.
//! Why:
//! The program keeps the terminal until the person has decided,
//! so no shell has to remember that a line is waiting.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function ask(question: Question): Decision; // throws when there is no terminal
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

/// Import the length of time.
/// What:
/// `Duration` is a length of time with its unit built in,
/// so seconds cannot be taken for milliseconds.
/// Why:
/// Enter counts only after such a length of time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a plain number of milliseconds.
/// const limit = 3_000;
/// ```
use std::time::Duration;

/// Import the stopwatch.
/// What:
/// `Instant` is a moment on a clock that only runs forward,
/// also when the time of the computer is set back.
/// Its sibling `SystemTime` is the time of day.
/// Why:
/// Says whether Enter counts already.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const started = performance.now();
/// ```
use std::time::Instant;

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
/// The typed text and how many of its characters are in front of the cursor.
/// Why:
/// fish leaves the cursor where it is,
/// and the question has to find the end of the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CursorInText } from './laying_out_the_question.ts';
/// ```
use crate::answering_the_shell_and_the_person::laying_out_the_question::CursorInText;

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
/// import { rowsBehindCursor } from './laying_out_the_question.ts';
/// ```
use crate::answering_the_shell_and_the_person::laying_out_the_question::rows_behind_cursor;

/// What:
/// How long no key may come before the question listens,
/// in billionths of a second.
/// Why:
/// Nobody can read a question and answer it in a fifth of a second,
/// so a key that comes earlier was meant for something else:
/// it was typed ahead,
/// it belongs to a paste,
/// or Enter bounced.
const QUIET: i64 = 200_000_000;

/// What:
/// How long Enter alone has to wait before it counts.
/// Why:
/// Enter has just been pressed to get here.
/// A person who presses it twice does so within half a second,
/// and a key that is held down starts to repeat after two thirds of a second at the latest,
/// which is what the X server waits by default (660 milliseconds).
/// Any other key shows that the person has seen the question,
/// and then Enter counts at once.
const ENTER_WAITS: Duration = Duration::from_millis(700);

/// What:
/// How long the rest of a key may take,
/// in billionths of a second.
/// Why:
/// An arrow key sends Escape and two more characters,
/// and Escape alone drops the line.
/// Over a slow connection the rest can come a little later.
const REST_OF_A_KEY: i64 = 150_000_000;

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
struct Terminal {
    /// The open terminal.
    file: File,
    /// The settings the shell had.
    before: Termios,
    /// How many rows of the typed text are below the cursor.
    /// The question starts behind them.
    rows_below: usize,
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
        let _ = self.file.flush();
        let _ = tcsetattr(&self.file, OptionalActions::Drain, &self.before);
    }
}

/// What:
/// What came in before the question could be read.
/// Why:
/// Most of it is thrown away,
/// and the person should know when that was more than a bounced Enter.
enum Early {
    /// Nothing that matters.
    Nothing,
    /// Keys that were meant for something else.
    Keys,
    /// Ctrl+C,
    /// which means the same before and after the question.
    Interrupt,
}

/// What:
/// Asks and waits for the answer.
/// `typed` is the text at the prompt with the place of its cursor,
/// or `None` when the cursor is at its end.
/// Why:
/// It fails only when there is no terminal to ask on,
/// and then the caller has to do without an answer.
pub fn ask(
    question: &Question,
    typed: Option<&CursorInText>,
) -> Result<Decision, String> {
    let mut terminal: Terminal = open_terminal()?;
    if let Some(text) = typed {
        let column: Option<usize> = column_of_cursor(&mut terminal)?;
        terminal.rows_below = rows_behind_cursor(text, column, screen_size(&terminal)?.columns);
    }
    // A message can be added while asking.
    let mut shown: Question = question.clone();
    let mut marked: usize = 0;
    draw(&mut terminal, &shown, marked)?;
    match throw_away_early_keys(&mut terminal)? {
        Early::Nothing => {}
        Early::Keys => {
            tell_about_early_keys(&mut shown);
            draw(&mut terminal, &shown, marked)?;
        }
        Early::Interrupt => return Ok(Decision::Drop),
    }
    let mut enter_counts_from: Instant = Instant::now() + ENTER_WAITS;
    loop {
        let keys: Vec<u8> = read_key(&mut terminal)?;
        match keys.as_slice() {
            // The connection to the terminal is gone.
            [] => return Ok(Decision::Drop),
            // The last one is Enter on the number pad.
            b"\r" | b"\n" | b"\x1bOM" => {
                if Instant::now() >= enter_counts_from {
                    return Ok(Decision::Run(marked));
                }
                // A key that is held down comes again and again,
                // and only letting go of it ends the waiting.
                enter_counts_from = Instant::now() + ENTER_WAITS;
                continue;
            }
            b"\t" => return Ok(Decision::Edit(marked)),
            // Ctrl+C,
            // Ctrl+D and Escape.
            b"\x03" | b"\x04" | b"\x1b" => return Ok(Decision::Drop),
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
            // Several keys at once are a paste and no answer,
            // and the rest of it is thrown away as well.
            _ => match throw_away_early_keys(&mut terminal)? {
                Early::Interrupt => return Ok(Decision::Drop),
                Early::Nothing | Early::Keys => tell_about_early_keys(&mut shown),
            },
        }
        enter_counts_from = Instant::now();
        draw(&mut terminal, &shown, marked)?;
    }
}

/// What:
/// Adds a message about keys that were thrown away.
/// Why:
/// Lines that were typed ahead are lost,
/// and without a word the person would wait for what they do.
fn tell_about_early_keys(question: &mut Question) {
    let message: String =
        String::from("before-enter: what you typed before this question was thrown away");
    if !question.messages.contains(&message) {
        question.messages.push(message);
    }
}

/// What:
/// Opens the terminal and makes it hand over each key at once.
/// Why:
/// Standard input is the typed line and standard output the answer for the hook,
/// so the question needs a way of its own.
/// `/dev/tty` is always the terminal a program was started from.
fn open_terminal() -> Result<Terminal, String> {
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
    };
    tcsetattr(&terminal.file, OptionalActions::Now, &raw)
        .map_err(|error| return format!("cannot change the settings of the terminal: {error}"))?;
    return Ok(terminal);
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
/// It gives `None` when no answer comes.
/// Why:
/// How much of a text is below the cursor depends on how wide the prompt is,
/// and nobody else can tell.
fn column_of_cursor(terminal: &mut Terminal) -> Result<Option<usize>, String> {
    write_to(terminal, "\x1b[6n")?;
    let mut answer: Vec<u8> = Vec::new();
    while has_input(terminal, QUIET)? {
        let more: Vec<u8> = read_waiting(terminal)?;
        if more.is_empty() {
            return Ok(None);
        }
        answer.extend(more);
        if let Some(column) = column_in(&answer) {
            return Ok(Some(column));
        }
    }
    return Ok(None);
}

/// What:
/// Finds the column in the answer of a terminal,
/// which looks like `ESC [ 12 ; 34 R`.
/// Why:
/// Keys that were typed ahead can stand in front of it.
fn column_in(answer: &[u8]) -> Option<usize> {
    // What:
    // `from_utf8_lossy` makes a text of bytes and replaces what is none.
    // `rsplit_once` cuts at the last place where a text occurs.
    // Why:
    // The question mark ends the function when a piece is missing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const column = /\x1b\[\d+;(\d+)R/.exec(answer)?.[1];
    // ```
    let text: String = String::from_utf8_lossy(answer).to_string();
    let (front, _) = text.rsplit_once('R')?;
    let (_, place) = front.rsplit_once("\x1b[")?;
    let (_, column) = place.split_once(';')?;
    return column.parse::<usize>().ok()?.checked_sub(1);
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
/// Throws away every key until none has come for a while.
/// Why:
/// These keys were pressed before the person can have read the question.
fn throw_away_early_keys(terminal: &mut Terminal) -> Result<Early, String> {
    let mut early: Early = Early::Nothing;
    while has_input(terminal, QUIET)? {
        let keys: Vec<u8> = read_waiting(terminal)?;
        // Without any byte the connection to the terminal is gone,
        // and 3 is Ctrl+C.
        if keys.is_empty() || keys.contains(&3) {
            return Ok(Early::Interrupt);
        }
        if keys.iter().any(|key| return !b"\r\n".contains(key)) {
            early = Early::Keys;
        }
    }
    return Ok(early);
}

/// What:
/// Waits for a key and gives its bytes.
/// Why:
/// Escape can be a key or the beginning of one,
/// and only waiting a moment tells.
fn read_key(terminal: &mut Terminal) -> Result<Vec<u8>, String> {
    let mut keys: Vec<u8> = read_waiting(terminal)?;
    if keys == b"\x1b" && has_input(terminal, REST_OF_A_KEY)? {
        keys.extend(read_waiting(terminal)?);
    }
    return Ok(keys);
}

/// What:
/// Waits until something was typed and gives all of it.
/// Why:
/// The bytes of one key arrive together,
/// so they are read together.
fn read_waiting(terminal: &mut Terminal) -> Result<Vec<u8>, String> {
    let mut buffer: [u8; 4096] = [0; 4096];
    let count: usize = terminal
        .file
        .read(&mut buffer)
        .map_err(|error| return format!("cannot read from the terminal: {error}"))?;
    return Ok(buffer[..count].to_vec());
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
        tv_sec: 0,
        tv_nsec: nanoseconds,
    };
    let ready: usize = poll(&mut waiting, Some(&limit))
        .map_err(|error| return format!("cannot wait for the terminal: {error}"))?;
    return Ok(ready > 0);
}
