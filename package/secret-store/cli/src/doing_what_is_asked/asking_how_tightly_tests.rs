//! What:
//! Whether the text of the question fits the choices.
//! Why:
//! A person chooses by the number in the text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('asking how tightly', () => {});
//! ```

/// What:
/// The parts under test.
/// Why:
/// The text is a file and the choices are code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CHOICES, QUESTION } from './asking_how_tightly.ts';
/// ```
use super::{
    CHOICES,
    LockTo,
    QUESTION,
};

/// Every choice has its number in the text and no number is left over.
/// The recommended one is the lock with Secure Boot.
#[test]
fn the_text_fits_the_choices() {
    let mut numbers: Vec<usize> = Vec::new();
    for line in QUESTION.lines() {
        if let Some((number, words)) = line.trim_start().split_once("  ")
            && let Ok(found) = number.parse::<usize>()
        {
            numbers.push(found);
            let is_recommended = words.contains("(recommended)");
            let choice = CHOICES.get(found - 1).expect("is a choice");
            assert_eq!(is_recommended, *choice == LockTo::SecureBoot, "{line}");
        }
    }
    let expected: Vec<usize> = (1..=CHOICES.len()).collect();
    assert_eq!(numbers, expected);
}
