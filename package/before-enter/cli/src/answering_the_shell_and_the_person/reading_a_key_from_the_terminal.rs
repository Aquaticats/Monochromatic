//! What:
//! Waits for a key on the terminal and gives its bytes in the classic encoding.
//! Why:
//! A fast person presses the next key before the last one has been dealt with,
//! and what is typed after the answer stays for the shell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function hasInput(terminal: Terminal, nanoseconds: number): boolean;
//! function readUpTo(terminal: Terminal, limit: number): Uint8Array;
//! function readKey(terminal: Terminal): Uint8Array;
//! ```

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
/// The terminal while a question is on it.
/// Why:
/// Keys are read from its open file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Terminal } from './the_terminal_while_the_question_is_on_it.ts';
/// ```
use crate::answering_the_shell_and_the_person::the_terminal_while_the_question_is_on_it::Terminal;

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
/// Waits for a key and gives its bytes in the classic encoding.
/// A pasted text counts as one key,
/// and nothing at all means that the connection to the terminal is gone.
/// Why:
/// A fast person presses the next key before the last one has been dealt with.
/// Reading a single byte at a time keeps the keys apart
/// and leaves what is typed after the answer to the shell.
pub(crate) fn read_key(terminal: &mut Terminal) -> Result<Vec<u8>, String> {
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
pub(crate) fn read_up_to(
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
pub(crate) fn has_input(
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
