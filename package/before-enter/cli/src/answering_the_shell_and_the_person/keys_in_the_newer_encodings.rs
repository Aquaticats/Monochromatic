//! What:
//! Translates keys from the newer encodings of terminals into the classic one.
//! Why:
//! Escape is a single byte that also begins every longer key,
//! so newer terminals can send keys in a form that cannot be mistaken:
//! Escape as `ESC [ 27 u` and Ctrl+C as `ESC [ 99 ; 5 u`.
//! Some shells and terminals leave that on at the prompt,
//! and whoever waits for an answer should not have to know every form of it.
//!
//! The form that ends in `u` is the [Kitty keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/).
//! xterm has an older one,
//! `ESC [ 27 ; 5 ; 99 ~`,
//! with the same two numbers the other way round.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function classicForm(key: Uint8Array): Uint8Array;
//! function endsWithCtrlC(input: Uint8Array): boolean;
//! function holdsCtrlC(input: Uint8Array): boolean;
//! ```

/// Escape,
/// which also begins every longer key.
const ESCAPE: u8 = 0x1b;

/// What Ctrl+C sends in the classic encoding.
const CTRL_C: u8 = 3;

/// How many bytes at the end of a text are enough to hold Ctrl+C in any encoding.
const LONGEST_CTRL_C: usize = 16;

/// The number that stands for Ctrl among the keys held down.
const CTRL: u32 = 4;

/// What:
/// Caps Lock and Num Lock,
/// added up.
/// Why:
/// Terminals report them like keys that are held down,
/// and Escape means the same with and without them.
const LOCKS: u32 = 64 + 128;

/// The 0 on the number pad.
/// The other digits follow it.
const NUMBER_PAD_0: u32 = 57399;

/// The 9 on the number pad.
const NUMBER_PAD_9: u32 = 57408;

/// Enter on the number pad.
const NUMBER_PAD_ENTER: u32 = 57414;

/// The arrow up on the number pad.
const NUMBER_PAD_UP: u32 = 57419;

/// The arrow down on the number pad.
const NUMBER_PAD_DOWN: u32 = 57420;

/// What:
/// A key in one of the newer encodings.
/// Why:
/// They all say the same two things in different places.
struct NewerKey {
    /// The number of the character,
    /// or a number of its own for a key without one.
    code: u32,
    /// The keys held down meanwhile,
    /// added up.
    held: u32,
}

/// What:
/// Gives the bytes that the same key sends in the classic encoding.
/// Any other key comes back as it is.
/// Why:
/// The question then has to know each key only once.
pub fn classic_form(key: &[u8]) -> Vec<u8> {
    // What:
    // `and_then` goes on only when there is a value,
    // and `unwrap_or_else` says what to take when there is none.
    // Why:
    // A key that is no answer in either encoding stays unknown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newer = newerKey(key);
    // return (newer && classicBytes(newer)) ?? key;
    // ```
    return newer_key(key)
        .and_then(|newer| return classic_bytes(&newer))
        .unwrap_or_else(|| return key.to_vec());
}

/// What:
/// Whether the last key in these bytes is Ctrl+C.
/// Why:
/// It is also looked for in pasted texts and in what was typed ahead,
/// where no single key has been read yet.
pub fn ends_with_ctrl_c(input: &[u8]) -> bool {
    if input.last() == Some(&CTRL_C) {
        return true;
    }
    // Only a short piece is looked at,
    // because a pasted text can be long and this is asked for each byte of it.
    let piece: &[u8] = &input[input.len().saturating_sub(LONGEST_CTRL_C)..];
    let Some(start) = piece.iter().rposition(|byte| return *byte == ESCAPE) else {
        return false;
    };
    return classic_form(&piece[start..]) == [CTRL_C];
}

/// What:
/// Whether Ctrl+C is anywhere in these bytes.
/// Why:
/// It means the same before and after the question is on the screen.
pub fn holds_ctrl_c(input: &[u8]) -> bool {
    return (1..=input.len()).any(|end| return ends_with_ctrl_c(&input[..end]));
}

/// What:
/// Reads the two numbers out of a key in a newer encoding.
/// It gives `None` for every other key and for one that was let go.
/// Why:
/// The encodings differ only in where these numbers stand.
fn newer_key(key: &[u8]) -> Option<NewerKey> {
    // What:
    // `from_utf8` makes a text of bytes and `ok` turns a failure into `None`.
    // Each `?` ends the function with `None` when something is missing.
    // Why:
    // Anything that looks different is no such key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = /^\x1b\[(.*)(.)$/.exec(key);
    // if (!found) return undefined;
    // const parts = found[1].split(';');
    // ```
    let text: &str = std::str::from_utf8(key).ok()?.strip_prefix("\x1b[")?;
    let end: char = text.chars().last()?;
    let parts: Vec<&str> = text.strip_suffix(end)?.split(';').collect();
    // What:
    // `match` compares the parts and the last character with each line
    // and gives names to the parts that can be anything.
    // Why:
    // The arrow keys keep their letter and only get the keys held down added,
    // so they are treated like those on the number pad.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (end === 'u') [code, held = ''] = parts;
    // else if (end === '~' && parts[0] === '27') [, held, code] = parts;
    // ```
    let (code, held): (u32, &str) = match (parts.as_slice(), end) {
        ([code], 'u') => (first_number(code)?, ""),
        ([code, held, ..], 'u') => (first_number(code)?, *held),
        (["27", held, code], '~') => (first_number(code)?, *held),
        (["1", held], 'A') => (NUMBER_PAD_UP, *held),
        (["1", held], 'B') => (NUMBER_PAD_DOWN, *held),
        _ => return None,
    };
    // Behind a colon stands what happened to the key,
    // and 3 means that it was let go.
    let (sum, event): (&str, &str) = held.split_once(':').unwrap_or((held, ""));
    if event == "3" {
        return None;
    }
    // The terminal adds 1,
    // and leaves the number out when no key is held down.
    let held_keys: u32 = if sum.is_empty() {
        0
    } else {
        sum.parse::<u32>().ok()?.checked_sub(1)?
    };
    return Some(NewerKey {
        code,
        // `!` turns every bit of a number around,
        // so this takes the two locks out.
        held: held_keys & !LOCKS,
    });
}

/// What:
/// The number in front of any colon.
/// Why:
/// Behind it stand the characters of the same key on other keyboards,
/// and they do not matter here.
fn first_number(text: &str) -> Option<u32> {
    return text.split(':').next()?.parse::<u32>().ok();
}

/// What:
/// The classic bytes of a key,
/// or `None` when the question has no use for it.
/// Why:
/// Shift+Enter or Alt with a digit are other keys than Enter and the digit,
/// and nobody has agreed to a line with them.
fn classic_bytes(key: &NewerKey) -> Option<Vec<u8>> {
    if key.held == CTRL {
        // In the classic encoding Ctrl takes a letter down to the first 32 characters,
        // which is how Ctrl+C becomes 3 and Ctrl+[ becomes Escape.
        let letter: u8 = u8::try_from(key.code).ok()?;
        return (b'@'..=b'~')
            .contains(&letter)
            .then(|| return vec![letter & 0x1f]);
    }
    if key.held != 0 {
        return None;
    }
    if (NUMBER_PAD_0..=NUMBER_PAD_9).contains(&key.code) {
        return Some((key.code - NUMBER_PAD_0).to_string().into_bytes());
    }
    if key.code == NUMBER_PAD_ENTER {
        return Some(vec![b'\r']);
    }
    if key.code == NUMBER_PAD_UP {
        return Some(b"\x1b[A".to_vec());
    }
    if key.code == NUMBER_PAD_DOWN {
        return Some(b"\x1b[B".to_vec());
    }
    // Escape,
    // Enter,
    // Tab and the digits have the number of their classic byte.
    return u8::try_from(key.code).ok().map(|byte| return vec![byte]);
}
