//! What:
//! Unit tests of the `du` argument parser:
//! the summarized forms the shortcut answers,
//! the size modes and their order,
//! and the commands whose options make it decline.
//! Why:
//! An option the parser accepts without reproducing its meaning would change a `du` answer,
//! so the declined cases are the guard.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // du-arguments.unit.test.ts
//! describe('parseDuArguments', () => { ... });
//! ```

/// Imports the owned operating-system text type for argument lists.
use std::ffi::OsString;

/// Imports the parser,
/// its options type,
/// the block-size reader and the size mode.
use super::{
    DuOptions,
    parse_block_size,
    parse_du_arguments,
};
use crate::du_total::size_text::OutputMode;

/// What:
/// `fn words(list: &[&str]) -> Vec<OsString>` turns short text literals into the owned argument list shape.
/// Why:
/// Every case reads as the words a shell would pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words = (list: string[]): string[] => [...list];
/// ```
fn words(list: &[&str]) -> Vec<OsString> {
    let mut owned: Vec<OsString> = Vec::new();
    for word in list {
        owned.push(OsString::from(*word));
    }
    return owned;
}

/// The common summarized spellings are accepted with their operands.
#[test]
fn summarized_spellings_are_accepted() {
    let options: DuOptions =
        parse_du_arguments(&words(&["-sh", "/folder"]), 1024).expect("a summarized human total");
    assert_eq!(
        options.output,
        OutputMode::Human {
            base: 1024
        }
    );
    assert_eq!(options.operands, words(&["/folder"]));
    assert!(!options.one_file_system);

    let long: DuOptions =
        parse_du_arguments(&words(&["--summarize", "/folder"]), 1024).expect("a summarized total");
    assert_eq!(
        long.output,
        OutputMode::Blocks {
            bytes_per_block: 1024
        }
    );

    let no_operand: DuOptions =
        parse_du_arguments(&words(&["-s"]), 1024).expect("the current directory");
    assert_eq!(no_operand.operands, words(&["."]));
}

/// The last size option decides the presentation,
/// as GNU `du` does.
#[test]
fn the_last_size_option_wins() {
    let bytes_last: DuOptions =
        parse_du_arguments(&words(&["-sh", "-B1", "/folder"]), 1024).expect("a total");
    assert_eq!(
        bytes_last.output,
        OutputMode::Blocks {
            bytes_per_block: 1
        }
    );

    let human_last: DuOptions = parse_du_arguments(
        &words(&["-s", "-B", "1", "--human-readable", "/folder"]),
        1024,
    )
    .expect("a total");
    assert_eq!(
        human_last.output,
        OutputMode::Human {
            base: 1024
        }
    );

    let decimal: DuOptions =
        parse_du_arguments(&words(&["-s", "--si", "/folder"]), 1024).expect("a total");
    assert_eq!(
        decimal.output,
        OutputMode::Human {
            base: 1000
        }
    );
}

/// Block-size expressions parse as GNU coreutils defines their suffixes.
#[test]
fn block_sizes_parse_their_suffixes() {
    assert_eq!(parse_block_size("1"), Some(1));
    assert_eq!(parse_block_size("1024"), Some(1024));
    assert_eq!(parse_block_size("2K"), Some(2048));
    assert_eq!(parse_block_size("3KiB"), Some(3 * 1024));
    assert_eq!(parse_block_size("4kB"), Some(4000));
    assert_eq!(parse_block_size("5M"), Some(5 * 1_048_576));
    assert_eq!(parse_block_size("0"), None);
    assert_eq!(parse_block_size("K"), None);
    assert_eq!(parse_block_size("1X"), None);
}

/// Commands whose output shape the shortcut does not reproduce are declined.
#[test]
fn other_du_commands_are_declined() {
    let declined: &[&[&str]] = &[
        &["/folder"],
        &["-h", "/folder"],
        &["-s", "-b", "/folder"],
        &["-s", "--apparent-size", "/folder"],
        &["-s", "-d0", "/folder"],
        &["-s", "--max-depth=1", "/folder"],
        &["-s", "--exclude=foo", "/folder"],
        &["-s", "--files0-from=list"],
        &["-s", "-L", "/folder"],
        &["-s", "--total", "/folder"],
        &["-s", "-B", "1X", "/folder"],
        &["-s", "--unknown", "/folder"],
    ];
    for words_case in declined {
        assert!(
            parse_du_arguments(&words(words_case), 1024).is_none(),
            "{words_case:?} must let the real du run"
        );
    }
}

/// The one-file-system flag is recorded and the double dash ends option reading.
#[test]
fn one_file_system_and_double_dash_are_read() {
    let options: DuOptions =
        parse_du_arguments(&words(&["-sx", "--", "-odd"]), 1024).expect("a total");
    assert!(options.one_file_system);
    assert_eq!(options.operands, words(&["-odd"]));
}
