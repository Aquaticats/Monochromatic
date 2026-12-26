//! What:
//! Which answers are understood.
//! Why:
//! A wrong guess would choose something that nobody meant.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('asking a question', () => {});
//! ```

/// What:
/// The parts under test.
/// Why:
/// They read what was typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readANumber, readYesOrNo } from './asking_a_question.ts';
/// ```
use super::{
    read_a_number,
    read_yes_or_no,
};

/// Only clear answers count.
#[test]
fn only_clear_answers_count() {
    for (typed, expected) in [
        ("y", Some(true)),
        ("YES", Some(true)),
        ("n", Some(false)),
        ("No", Some(false)),
        ("", None),
        ("yn", None),
    ] {
        assert_eq!(read_yes_or_no(typed), expected, "{typed}");
    }
    let (highest, usual) = (3, 2);
    for number in 1..=highest {
        assert_eq!(
            read_a_number(&number.to_string(), highest, usual),
            Some(number)
        );
    }
    assert_eq!(read_a_number("", highest, usual), Some(usual));
    for typed in ["0", &(highest + 1).to_string(), "-1", "x"] {
        assert_eq!(read_a_number(typed, highest, usual), None, "{typed}");
    }
}
