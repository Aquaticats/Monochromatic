//! What:
//! Turning a line into one line of the journal.
//! Why:
//! Untrusted text from a container must not start a second line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('lines in the journal', () => {});
//! ```

/// What:
/// The helper under test.
/// Why:
/// Sending to the journal of the tests would be noise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { oneLine } from './lines_in_the_journal.ts';
/// ```
use super::one_line;

/// Line breaks and other control signs become spaces,
/// and ordinary text stays as it is.
#[test]
fn a_line_stays_one_line() {
    assert_eq!(one_line("a\nb\rc\td"), "a b c d");
    assert_eq!(one_line("é and text"), "é and text");
}
