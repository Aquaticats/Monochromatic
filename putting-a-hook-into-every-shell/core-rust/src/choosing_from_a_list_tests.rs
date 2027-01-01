//! What:
//! What keys do to the list and how it looks.
//! Why:
//! The terminal itself is not needed for that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('choosing from a list', () => {});
//! ```

/// What:
/// The standard library's part for reading and writing.
/// Why:
/// Keys are read from a text here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Readable } from 'node:stream';
/// ```
use std::io::Read;

/// What:
/// The parts under test.
/// Why:
/// Together they are the whole list without its terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { drawn, nextKey, pressed } from './choosing_from_a_list.ts';
/// ```
use super::{
    Entry,
    Key,
    drawn,
    next_key,
    pressed,
};

/// Three entries,
/// and only the second is ticked.
fn three() -> Vec<Entry> {
    let mut entries: Vec<Entry> = Vec::new();
    for (name, ticked) in [("fish", false), ("bash", true), ("zsh", false)] {
        entries.push(Entry {
            name: String::from(name),
            about: format!("~/{name}"),
            ticked,
        });
    }
    return entries;
}

/// Every way in which terminals send a key is understood.
/// An unknown one does nothing and swallows nothing behind it.
#[test]
fn keys_are_understood() {
    let typed: &[u8] = b"\x1b[A\x1bOB\x1b[1;2A\x1b[3~kj \r\nx\x1b q\x03";
    let mut bytes = typed.bytes().peekable();
    let mut keys: Vec<Key> = Vec::new();
    while bytes.peek().is_some() {
        keys.push(next_key(&mut bytes).expect("reads"));
    }
    assert_eq!(
        keys,
        [
            Key::Up,
            Key::Down,
            Key::Up,
            Key::Other,
            Key::Up,
            Key::Down,
            Key::Space,
            Key::Enter,
            Key::Enter,
            Key::Other,
            Key::Other,
            Key::Space,
            Key::Cancel,
            Key::Cancel,
        ]
    );
    assert_eq!(next_key(&mut bytes).expect("reads"), Key::Cancel);
}

/// Moving goes around at both ends,
/// and only the space bar changes an entry.
#[test]
fn keys_move_and_tick() {
    let mut entries = three();
    let mut at: usize = 0;
    for (key, expected) in [
        (Key::Up, 2),
        (Key::Space, 2),
        (Key::Down, 0),
        (Key::Down, 1),
        (Key::Space, 1),
        (Key::Other, 1),
    ] {
        at = pressed(key, &mut entries, at);
        assert_eq!(at, expected, "{key:?}");
    }
    let ticked: Vec<bool> = entries.iter().map(|entry| return entry.ticked).collect();
    assert_eq!(ticked, [false, false, true]);
    assert_eq!(pressed(Key::Space, &mut [], 0), 0);
}

/// The present entry and the ticked one can be told apart without colour.
/// No line is as wide as the terminal.
#[test]
fn the_list_is_readable() {
    let lines = drawn(&three(), 1, 80);
    assert_eq!(lines[0], "  [ ] fish  ~/fish\r\n");
    assert_eq!(lines[1], "\x1b[1m> [x] bash  ~/bash\x1b[0m\r\n");
    assert_eq!(lines[2], "  [ ] zsh   ~/zsh\r\n");
    assert_eq!(lines.len(), 4);
    for line in drawn(&three(), 0, 10) {
        let text = line
            .replace("\x1b[1m", "")
            .replace("\x1b[0m", "")
            .replace("\r\n", "");
        assert!(text.chars().count() < 10, "{text}");
    }
}
