//! What:
//!  Controls of one character's kind and of where a word begins.
//! Why:
//!  Every later count stands on these two answers,
//!  and the case-change boundaries are the part of the reading a person would not guess.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(isWordBoundary([..."runWith"], 3)).toBe(true);
//! ```

/// The two readings this control covers.
use super::{
    CharKind,
    char_kind,
    is_word_boundary,
};

/// One character's kind,
/// over the four kinds and the boundaries between them.
#[test]
fn a_character_is_one_of_four_kinds() {
    for (character, kind) in [
        ('0', CharKind::Digit),
        ('7', CharKind::Digit),
        ('A', CharKind::Upper),
        ('z', CharKind::Lower),
        ('-', CharKind::Separator),
        ('/', CharKind::Separator),
        (' ', CharKind::Separator),
        ('_', CharKind::Separator),
        // A letter outside ASCII keeps its case: the rule's classifier reads any character a name holds.
        ('Ж', CharKind::Upper),
        ('ж', CharKind::Lower),
    ] {
        assert_eq!(char_kind(character,), kind, "{character}");
    }
}

/// A word begins where a lowercase letter or a digit gives way to an uppercase one,
///  and where an acronym run ends,
///  which is what makes a camel-case name more than one word.
#[test]
fn a_case_change_begins_a_word() {
    // What: `"runWith"`, `"e2eSlice"` and `"HTTPRequest"` as character lists, which the reading takes.
    // Why:  The boundary at each index is the whole question this control asks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runWith = [...'runWith'];
    // ```
    let run_with: Vec<char> = "runWith".chars().collect::<Vec<char>>();
    let digit_to_upper: Vec<char> = "e2eSlice".chars().collect::<Vec<char>>();
    let acronym: Vec<char> = "HTTPRequest".chars().collect::<Vec<char>>();
    // `3` is where `W` stands: a lowercase letter before it and an uppercase one at it.
    assert!(is_word_boundary(run_with.as_slice(), 3,));
    assert!(!is_word_boundary(run_with.as_slice(), 2,));
    // `3` is where `S` stands after the digit `2`.
    assert!(is_word_boundary(digit_to_upper.as_slice(), 3,));
    // `4` is where `R` stands after `P`: the acronym run is over there.
    assert!(is_word_boundary(acronym.as_slice(), 4,));
    assert!(!is_word_boundary(acronym.as_slice(), 3,));
    // Nothing begins before the first character or after the last one.
    assert!(!is_word_boundary(run_with.as_slice(), 0,));
    assert!(!is_word_boundary(run_with.as_slice(), 7,));
}
