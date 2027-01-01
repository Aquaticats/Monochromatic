//! What:
//! The terminal while a question is on it,
//! and putting its settings back afterwards.
//! Why:
//! The question is drawn on the terminal the person typed on,
//! and the shell goes on using it after the program ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function openTerminal(): Terminal; // throws when there is none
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
/// The terminal while a question is on it.
/// Why:
/// Whatever was changed has to be put back,
/// also when the program ends in an unexpected way,
/// because the shell goes on using the same terminal.
pub struct Terminal {
    /// The open terminal.
    pub(crate) file: File,
    /// The settings the shell had.
    before: Termios,
    /// How many rows of the typed text are below the cursor.
    /// The question starts behind them.
    pub(crate) rows_below: usize,
    /// Whether this program asked the terminal to mark pasted texts.
    pub(crate) marks_pastes: bool,
    /// How many rows the cursor is below the start of a line that this program drew,
    /// or `None` when the shell drew the line itself.
    pub(crate) rows_above: Option<usize>,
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
pub(crate) fn down(rows: usize) -> String {
    if rows == 0 {
        return String::new();
    }
    return format!("\x1b[{rows}B");
}

/// What:
/// Writes a text to the terminal at once.
/// Why:
/// Half a question on the screen would flicker.
pub(crate) fn write_to(
    terminal: &mut Terminal,
    text: &str,
) -> Result<(), String> {
    return terminal
        .file
        .write_all(text.as_bytes())
        .and_then(|()| return terminal.file.flush())
        .map_err(|error| return format!("cannot write to the terminal: {error}"));
}
