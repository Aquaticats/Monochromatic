//! What:
//! What becomes of a value that comes from a file.
//! Why:
//! One wrong byte makes a key useless.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('changing a secret', () => {});
//! ```

/// What:
/// The functions under test.
/// Why:
/// Every test gives them a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { everythingFrom, removeTheAddedLineBreak } from './changing_a_secret.ts';
/// ```
use super::{
    OsString,
    TheKey,
    everything_from,
    refuse_a_value_on_the_line,
    remove_the_added_line_break,
    without_the_public_half,
};

/// Only the line break that was added to a single line goes.
/// A value with several lines stays as it is,
/// and so does one that ends without a line break.
#[test]
fn only_an_added_line_break_goes() {
    for (value, expected) in [
        ("key\n", "key"),
        ("key\r\n", "key"),
        ("key", "key"),
        ("key ", "key "),
        ("a\nb\n", "a\nb\n"),
        ("a\nb", "a\nb"),
        ("\n", ""),
        ("", ""),
    ] {
        let mut bytes: Vec<u8> = value.as_bytes().to_vec();
        remove_the_added_line_break(&mut bytes);
        assert_eq!(bytes, expected.as_bytes(), "{value:?}");
    }
}

/// The person's side reads a value and hands it to the administrator's side,
/// which reads it again.
/// The second time must not take anything away.
#[test]
fn reading_a_value_twice_is_like_reading_it_once() {
    for value in ["key\n", "key\r\n", "key", "a\nb\n", "a\nb", "key\n\n", "\n"] {
        let once = everything_from(value.as_bytes()).expect("reads");
        let twice = everything_from(once.as_slice()).expect("reads");
        assert_eq!(once, twice, "{value:?}");
    }
}

/// A value on the line is refused and not repeated.
/// The message shows what to type instead.
#[test]
fn a_value_on_the_line_is_refused() {
    refuse_a_value_on_the_line("GH_TOKEN", &[]).expect("is only a name");
    for (name, more) in [
        ("GH_TOKEN", vec![OsString::from("hunter2")]),
        ("GH_TOKEN=hunter2", vec![]),
        (
            "GH_TOKEN",
            vec![OsString::from("="), OsString::from("hunter2")],
        ),
    ] {
        let words = refuse_a_value_on_the_line(name, &more).expect_err("is refused");
        assert!(!words.contains("hunter2"), "{words}");
        assert!(words.ends_with("secret set GH_TOKEN"), "{words}");
    }
}

/// One line is enough to have the same key again.
/// It opens what was locked before,
/// so its two halves are the same as well.
#[test]
fn one_line_is_the_whole_key() {
    let key = TheKey::new_random();
    let whole = key.to_text();
    let line = without_the_public_half(&whole);
    assert!(!line.contains('#') && !line.contains('\n') && !line.is_empty());
    let again = TheKey::from_text(line).expect("is a key");
    assert_eq!(*again.to_text(), *whole);
}
