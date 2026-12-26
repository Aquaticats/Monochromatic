//! What:
//! Reads a value from the terminal without showing it.
//! Why:
//! Somebody may stand behind the person,
//! and terminals keep what was shown.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: @inquirer/password
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Every key is read by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdin`.
/// ```
use std::io::{
    self,
    BufRead,
    Write,
};

/// What:
/// Settings of a terminal.
/// Why:
/// Showing what is typed is one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdin.setRawMode(true);
/// ```
use rustix::termios::{
    LocalModes,
    OptionalActions,
    Termios,
    tcgetattr,
    tcsetattr,
};

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// What is typed here is a secret.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// Writes a line beside the answer.
/// Why:
/// A reader that has gone away must not end the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { remark } from '../telling_the_person/lines_for_a_person.ts';
/// ```
use crate::telling_the_person::lines_for_a_person::remark;

/// What:
/// The key that ends the value.
/// Why:
/// A terminal sends one of these for Enter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENTER = ['\\n', '\\r'];
/// ```
const ENTER: [u8; 2] = *b"\n\r";

/// What:
/// Ctrl and C.
/// Why:
/// The terminal hands it over like any key while nothing is shown.
/// Otherwise the program would end at once,
/// and the terminal would go on hiding everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CANCEL = '\\u0003';
/// ```
const CANCEL: u8 = 0x03;

/// What:
/// The keys that take back the last character.
/// Why:
/// Terminals differ in which of the two they send.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKE_BACK = ['\\u007f', '\\b'];
/// ```
const TAKE_BACK: [u8; 2] = [0x7f, 0x08];

/// What:
/// Ctrl and U,
/// which takes back everything.
/// Why:
/// It works like this in every shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKE_ALL_BACK = '\\u0015';
/// ```
const TAKE_ALL_BACK: u8 = 0x15;

/// What:
/// A terminal that hides what is typed.
/// It goes back to how it was when this value goes away.
/// Why:
/// That happens also when reading fails in the middle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Hidden { [Symbol.dispose]() { process.stdin.setRawMode(false); } }
/// ```
pub struct Hidden {
    /// How the terminal was before.
    before: Termios,
}

/// What:
/// Switching the hiding on.
/// Why:
/// Switching it off happens by itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdin.setRawMode(true);
/// ```
impl Hidden {
    /// What:
    /// Stops the terminal from showing keys,
    /// from collecting a whole line and from ending programs.
    /// Why:
    /// A terminal that collects lines cuts them off after 4096 bytes,
    /// and some keys are longer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor()
    /// ```
    pub fn begin() -> io::Result<Hidden> {
        let before: Termios = tcgetattr(io::stdin())?;
        let mut hidden: Termios = before.clone();
        hidden.local_modes &= !(LocalModes::ECHO | LocalModes::ICANON | LocalModes::ISIG);
        tcsetattr(io::stdin(), OptionalActions::Flush, &hidden)?;
        return Ok(Hidden {
            before,
        });
    }
}

/// What:
/// Puts the terminal back.
/// Why:
/// Rust calls this by itself when the value goes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { process.stdin.setRawMode(false); }
/// ```
impl Drop for Hidden {
    /// Sets everything as it was.
    fn drop(&mut self) {
        if let Err(problem) = tcsetattr(io::stdin(), OptionalActions::Flush, &self.before) {
            remark(&format!(
                "secret: the terminal still hides what you type; type: reset ({problem})"
            ));
        }
    }
}

/// What:
/// Asks for a value and reads it.
/// Why:
/// The number of characters is told afterwards.
/// A value that was pasted twice or only in part shows by that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readAHiddenValue(question: string): Promise<string>
/// ```
pub fn read_a_hidden_value(question: &str) -> io::Result<Zeroizing<Vec<u8>>> {
    io::stderr().write_all(question.as_bytes())?;
    io::stderr().flush()?;
    let hidden: Hidden = Hidden::begin()?;
    let value: io::Result<Zeroizing<Vec<u8>>> = collect(io::stdin().lock());
    drop(hidden);
    if let Ok(typed) = &value {
        remark(&format!(
            "({} characters)",
            String::from_utf8_lossy(typed).chars().count()
        ));
    } else {
        remark("");
    }
    return value;
}

/// What:
/// Collects keys until Enter.
/// Why:
/// It is apart from the terminal so that it can be tested.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function collect(keys: Readable): Promise<string>
/// ```
fn collect(keys: impl BufRead) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut value: Zeroizing<Vec<u8>> = Zeroizing::new(Vec::new());
    for key in keys.bytes() {
        let byte: u8 = key?;
        if ENTER.contains(&byte) {
            return Ok(value);
        }
        if byte == CANCEL {
            return Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "nothing was changed",
            ));
        }
        if TAKE_BACK.contains(&byte) {
            take_back_one(&mut value);
        } else if byte == TAKE_ALL_BACK {
            value.clear();
        } else {
            value.push(byte);
        }
    }
    return Ok(value);
}

/// What:
/// Takes back the last character,
/// which can have several bytes.
/// Why:
/// With only one of them gone the value would be no text any more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const takeBackOne = (value: string) => [...value].slice(0, -1).join('');
/// ```
fn take_back_one(value: &mut Vec<u8>) {
    // In this encoding,
    // every byte of a character but its first begins with the bits 10.
    while let Some(byte) = value.pop() {
        if byte & 0b1100_0000 != 0b1000_0000 {
            return;
        }
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // reading_a_hidden_value.unit.test.ts
/// ```
#[cfg(test)]
#[path = "reading_a_hidden_value_tests.rs"]
mod tests;
