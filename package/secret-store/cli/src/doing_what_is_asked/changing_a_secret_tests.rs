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
/// The function under test.
/// Why:
/// Every test gives it a value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { removeTheAddedLineBreak } from './changing_a_secret.ts';
/// ```
use super::remove_the_added_line_break;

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
