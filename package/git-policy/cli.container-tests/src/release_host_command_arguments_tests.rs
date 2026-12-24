//! What:
//!  The unit cases for release host command filter parsing.
//! Why:
//!  Every captured separator position and hyphen-leading word must reach the shared gate as a filter,
//!  and every literal separator must be dropped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! parseTestFilters(['--', 'filter::']);
//! ```

/// What:
///  Imports the parser from its parent module.
///  `super::*` brings `parse_test_filters` into this sibling test file.
/// Why:
///  The cases call the exported conversion directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseTestFilters } from './native-release-host-controls.ts';
/// ```
use super::*;

/// What:
///  `parse_words` converts borrowed test words and runs the parser.
///  `&[&str]` keeps each case readable as literals;
///  the returned `Vec<String>` is the parser's owned filter list.
/// Why:
///  Every unit case uses the same call shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseTestFilters(words);
/// ```
fn parse_words(words: &[&str]) -> Vec<String> {
    // `Vec::new` collects owned words for the parser's borrowed input.
    let mut owned: Vec<String> = Vec::new();
    for word in words {
        // `.to_owned()` owns each literal test word.
        owned.push((*word).to_owned());
    }
    // `parse_test_filters` parses the owned words into filters.
    let parsed: Vec<String> = match parse_test_filters(owned.as_slice()) {
        Ok(filters) => filters,
        Err(error) => {
            // `panic!` reports an unexpected clap refusal for a test word.
            panic!("test words were refused: {error}");
        }
    };
    return parsed;
}

/// What:
///  `filters_and_separators_match_the_typescript_rule` checks the captured
///  separator positions and hyphen-leading words.
/// Why:
///  The TypeScript keeps every word except a literal `--`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseTestFilters(['--'])).toEqual([]);
/// ```
#[test]
fn filters_and_separators_match_the_typescript_rule() {
    assert_eq!(parse_words(&[]), Vec::<String>::new());
    assert_eq!(
        parse_words(&["subvolume::"]),
        vec![String::from("subvolume::")]
    );
    assert_eq!(parse_words(&["--"]), Vec::<String>::new());
    assert_eq!(parse_words(&["--", "--"]), Vec::<String>::new());
    assert_eq!(
        parse_words(&["--", "subvolume::"]),
        vec![String::from("subvolume::")]
    );
    assert_eq!(
        parse_words(&["first::", "--", "second::", "--", "third::"]),
        vec![
            String::from("first::"),
            String::from("second::"),
            String::from("third::"),
        ]
    );
    assert_eq!(
        parse_words(&["--help", "--version", "-h", "--unknown", "-"]),
        vec![
            String::from("--help"),
            String::from("--version"),
            String::from("-h"),
            String::from("--unknown"),
            String::from("-"),
        ]
    );
    assert_eq!(parse_words(&[""]), vec![String::new()]);
    assert_eq!(
        parse_words(&["--=value", "--", "--help"]),
        vec![String::from("--=value"), String::from("--help")]
    );
}
