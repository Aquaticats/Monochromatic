//! Controls for the text of an outcome.

/// Everything in the file under test.
use super::*;

/// Every reason the crate gives has its own word,
/// and the crate's words come last.
// `#[test]` hands the function to the test runner, and a failing `assert_eq!` fails it.
#[test]
fn each_reason_has_its_word_and_keeps_the_words() {
    // What:     `[..]` is a fixed list and each entry a pair: the error and the answer expected for it.
    //           `.into()` turns the built-in text into the owned `String` the case carries.
    // Why:      One loop checks every case of the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [error, expected] of cases) expect(notificationFailed(error)).toBe(expected);
    // ```
    let cases: [(NotificationError, &str); 6] = [
        (
            NotificationError::NoService("words".into()),
            "failed\nno-service\nno notification service: words",
        ),
        (
            NotificationError::Refused("words".into()),
            "failed\nrefused\nnotifications are refused: words",
        ),
        (
            NotificationError::NotAskedYet,
            "failed\nnot-asked-yet\nthe permission to notify was not asked for yet",
        ),
        (
            NotificationError::NoAnswer("words".into()),
            "failed\nno-answer\nno answer in time: words",
        ),
        (
            NotificationError::NotBuilt,
            "failed\nnot-built\nnotifications are not built for this system yet",
        ),
        (
            NotificationError::Other("words".into()),
            "failed\nother\nwords",
        ),
    ];
    // `&cases` lends the list, and `(error, expected)` takes each borrowed pair apart.
    for (error, expected) in &cases {
        // `*expected` is the text behind the borrowed entry.
        assert_eq!(notification_failed(error), *expected);
    }
}

/// A zero byte inside a text does not cut it short.
#[test]
fn a_zero_byte_becomes_a_mark() {
    // `.to_string_lossy()` reads the C text back as Unicode.
    assert_eq!(c_text("a\0b").to_string_lossy(), "a\u{fffd}b");
}
