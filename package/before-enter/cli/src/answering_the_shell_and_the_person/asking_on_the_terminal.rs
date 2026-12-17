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
/// How long the rest of a key may take,
/// in billionths of a second.
/// Why:
/// An arrow key sends Escape and two more characters,
/// and Escape alone drops the line.
/// Over a slow connection the rest can come a little later.
const REST_OF_A_KEY: i64 = 50_000_000;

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
/// Asks and waits for the answer.
/// Why:
/// It fails only when there is no terminal to ask on,
/// and then the caller has to do without an answer.
/// `rows_below` is how many rows of the typed text are below the cursor,
/// which only the shell can know.
pub fn ask(
    question: &Question,
    rows_below: usize,
) -> Result<Decision, String> {
    let mut terminal: Terminal = open_terminal(rows_below)?;
    let size = tcgetwinsize(&terminal.file)
        .map_err(|error| return format!("cannot read the size of the terminal: {error}"))?;
    let height: usize = usize::from(size.ws_row);
    let mut marked: usize = 0;
    make_room(&mut terminal, question_rows(question, marked, height).len())?;
    draw(&mut terminal, &question_rows(question, marked, height))?;
    // Ctrl+C is the one key that is welcome at any time.
    if wait_until_quiet(&mut terminal)? {
        return Ok(Decision::Drop);
    }
    loop {
        let keys: Vec<u8> = read_key(&mut terminal)?;
        match keys.as_slice() {
            // The connection to the terminal is gone.
            [] => return Ok(Decision::Drop),
            b"\r" | b"\n" => return Ok(Decision::Run(marked)),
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
            _ => {
                if wait_until_quiet(&mut terminal)? {
                    return Ok(Decision::Drop);
                }
            }
        }
        draw(&mut terminal, &question_rows(question, marked, height))?;
    }
}

/// What:
/// Opens the terminal and makes it hand over each key at once.
/// Why:
/// Standard input is the typed line and standard output the answer for the hook,
/// so the question needs a way of its own.
/// `/dev/tty` is always the terminal a program was started from.
fn open_terminal(rows_below: usize) -> Result<Terminal, String> {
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
        rows_below,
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
/// Makes sure that there are enough rows below the cursor.
/// Why:
/// At the bottom of the screen the rows above have to move up first.
/// `ESC D` goes down one row and keeps the column,
/// and it moves everything up when there is no row left.
fn make_room(
    terminal: &mut Terminal,
    rows: usize,
) -> Result<(), String> {
    let needed: usize = rows + terminal.rows_below;
    let room: String = "\x1bD".repeat(needed);
    // `?25l` hides the cursor,
    // which would seem to wait in the typed line.
    // `?7l` cuts long rows at the edge,
    // so that each row stays a single one.
    return write_to(terminal, &format!("{room}\x1b[{needed}A\x1b[?25l\x1b[?7l"));
}

/// What:
/// Draws the rows below the cursor and goes back to where it was.
/// Why:
/// The shell believes that the cursor has not moved.
fn draw(
    terminal: &mut Terminal,
    rows: &[String],
) -> Result<(), String> {
    let mut text: String = format!("\x1b7{}", down(terminal.rows_below));
    for row in rows {
        // `2K` clears the row before something new is written into it.
        text.push_str("\r\n\x1b[2K");
        text.push_str(row);
    }
    text.push_str("\x1b8");
    return write_to(terminal, &text);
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
/// It says whether Ctrl+C was among them.
/// Why:
/// These keys were pressed before the person can have read the question.
/// Ctrl+C means the same before and after it.
fn wait_until_quiet(terminal: &mut Terminal) -> Result<bool, String> {
    while has_input(terminal, QUIET)? {
        let keys: Vec<u8> = read_waiting(terminal)?;
        if keys.is_empty() || keys.contains(&3) {
            return Ok(true);
        }
    }
    return Ok(false);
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
