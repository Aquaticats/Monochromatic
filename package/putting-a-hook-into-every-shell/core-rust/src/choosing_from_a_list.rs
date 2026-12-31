//! What:
//! A list in the terminal in which a person ticks what they want.
//! Why:
//! It shows what is ticked already,
//! and one key changes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // npm: `checkbox` from @inquirer/prompts
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Keys come in and lines go out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdin` and `process.stderr`.
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// What:
/// A terminal that does not show the keys,
/// and how wide it is.
/// Why:
/// It gives each key at once,
/// and a line that breaks in two would spoil the drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Hidden, terminalWidth } from './setting_the_terminal_for_keys.ts';
/// ```
use crate::setting_the_terminal_for_keys::{
    Hidden,
    terminal_width,
};

/// What:
/// The keys that mean something here.
/// Why:
/// A terminal sends some of them as several bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Key = 'up' | 'down' | 'space' | 'enter' | 'cancel' | 'other';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Key {
    /// The arrow up,
    /// or `k`.
    Up,
    /// The arrow down,
    /// or `j`.
    Down,
    /// The space bar.
    Space,
    /// Enter.
    Enter,
    /// Ctrl and C,
    /// or `q`.
    Cancel,
    /// Everything else.
    Other,
}

/// What:
/// One line of the list.
/// Why:
/// The name is short,
/// and what is behind it says more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Entry = { name: string; about: string; ticked: boolean };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Entry {
    /// What it is called.
    pub name: String,
    /// More about it.
    pub about: String,
    /// Whether it is ticked.
    pub ticked: bool,
}

/// What:
/// Shows the heading and the list until the person is done,
/// and gives back what is ticked then.
/// `None` means that they do not want to change anything.
/// Why:
/// The list goes to where messages go,
/// so the answer of the command stays apart from it.
/// The heading is shown here and not by the caller,
/// because changing the terminal mode throws away every key pressed before it:
/// with the heading on the screen first,
/// a person who answered it at once pressed keys that never arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function choose(heading: string, entries: Entry[]): Promise<Entry[] | undefined>
/// ```
pub fn choose(
    heading: &str,
    mut entries: Vec<Entry>,
) -> io::Result<Option<Vec<Entry>>> {
    let width: usize = terminal_width();
    // What:
    // `Hidden` changes the terminal mode and puts it back when the value drops at the end of this function.
    // Why:
    // A key has to arrive without Enter and without showing which letter it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // using hidden = Hidden.begin();
    // ```
    let _hidden: Hidden = Hidden::begin()?;
    let mut keys = io::stdin().lock().bytes().peekable();
    let mut at: usize = 0;
    let mut out: io::Stderr = io::stderr();
    // From here on every key counts, so this is the first thing the person sees.
    writeln!(out, "{heading}")?;
    loop {
        let lines: Vec<String> = drawn(&entries, at, width);
        out.write_all(lines.concat().as_bytes())?;
        out.flush()?;
        let key: Key = next_key(&mut keys)?;
        match key {
            Key::Enter => return Ok(Some(entries)),
            Key::Cancel => return Ok(None),
            _ => at = pressed(key, &mut entries, at),
        }
        // Back to the first line, and everything from there is wiped.
        write!(out, "\x1b[{}A\x1b[J", lines.len())?;
    }
}

/// What:
/// What a key does to the list.
/// It gives back which entry is the present one afterwards.
/// Why:
/// Behind the last one the first comes again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pressed(key: Key, entries: Entry[], at: number): number
/// ```
fn pressed(
    key: Key,
    entries: &mut [Entry],
    at: usize,
) -> usize {
    let count: usize = entries.len().max(1);
    match key {
        Key::Up => return (at + count - 1) % count,
        Key::Down => return (at + 1) % count,
        Key::Space => {
            if let Some(entry) = entries.get_mut(at) {
                entry.ticked = !entry.ticked;
            }
        }
        Key::Enter | Key::Cancel | Key::Other => {}
    }
    return at;
}

/// What:
/// The lines of the list as they are now.
/// Why:
/// The present entry has a mark in front and is bold,
/// and a ticked one has a cross between its brackets.
/// So neither needs a colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drawn(entries: Entry[], at: number, width: number): string[]
/// ```
fn drawn(
    entries: &[Entry],
    at: usize,
    width: usize,
) -> Vec<String> {
    let mut widest: usize = 0;
    for entry in entries {
        widest = widest.max(entry.name.chars().count());
    }
    let mut lines: Vec<String> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let mark: char = if index == at { '>' } else { ' ' };
        let tick: char = if entry.ticked { 'x' } else { ' ' };
        let text: String = shortened(
            &format!("{mark} [{tick}] {:widest$}  {}", entry.name, entry.about),
            width,
        );
        lines.push(if index == at {
            format!("\x1b[1m{text}\x1b[0m\r\n")
        } else {
            format!("{text}\r\n")
        });
    }
    let help: String = shortened(
        "Up and Down move, Space ticks, Enter saves, Ctrl+C changes nothing.",
        width,
    );
    lines.push(format!("{help}\r\n"));
    return lines;
}

/// What:
/// A text that fits into one line of the terminal.
/// Why:
/// The last column stays free,
/// because some terminals go to the next line after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shortened = (text: string, width: number) => [...text].slice(0, width - 1).join('');
/// ```
fn shortened(
    text: &str,
    width: usize,
) -> String {
    return text.chars().take(width.saturating_sub(1)).collect();
}

/// What:
/// Reads one key.
/// Why:
/// An arrow begins with the sign for Escape,
/// then `[` or `O`,
/// and ends with a letter.
/// When the terminal goes away,
/// nobody has agreed to anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function nextKey(bytes: AsyncIterator<number>): Promise<Key>
/// ```
fn next_key<Bytes: Iterator<Item = io::Result<u8>>>(
    bytes: &mut std::iter::Peekable<Bytes>
) -> io::Result<Key> {
    let Some(first) = bytes.next() else {
        return Ok(Key::Cancel);
    };
    return Ok(match first? {
        b'\r' | b'\n' => Key::Enter,
        b' ' => Key::Space,
        b'k' => Key::Up,
        b'j' => Key::Down,
        b'q' | 0x03 => Key::Cancel,
        0x1b => {
            // Escape by itself is followed by another key, which counts as usual.
            if !matches!(bytes.peek(), Some(Ok(b'[' | b'O'))) {
                return Ok(Key::Other);
            }
            bytes.next();
            loop {
                match bytes.next() {
                    Some(Ok(b'A')) => return Ok(Key::Up),
                    Some(Ok(b'B')) => return Ok(Key::Down),
                    Some(Ok(0x40..=0x7e)) => return Ok(Key::Other),
                    Some(Ok(_)) => {}
                    Some(Err(problem)) => return Err(problem),
                    None => return Ok(Key::Cancel),
                }
            }
        }
        _ => Key::Other,
    });
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // choosing_from_a_list.unit.test.ts
/// ```
#[cfg(test)]
#[path = "choosing_from_a_list_tests.rs"]
mod tests;
