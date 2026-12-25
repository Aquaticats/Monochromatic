//! The reading of a record of `strace`.

/// The reading that is tested.
/// What:
///     `super::` is the file that holds these tests.
/// Why:
///     The tests call it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { straceOptions } from './files-and-programs-opened.ts';
/// ```
use super::strace_options;

/// What:
///     The record's file is the last word,
///     after `--output`.
///     `#[test]` marks a function the test runner calls.
/// Why:
///     `strace` takes the program to trace after these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the options end in the record', () => { });
/// ```
#[test]
fn the_options_name_the_record_last() {
    // `Path::new` lends a text as a path.
    let words = strace_options(std::path::Path::new("/a/record"));
    // `.last()` is the last word or nothing.
    assert_eq!(
        words.last().and_then(|word| return word.to_str()),
        Some("/a/record")
    );
    assert!(
        words.iter().any(|word| return word == "--daemonize"),
        "{words:?}"
    );
}
