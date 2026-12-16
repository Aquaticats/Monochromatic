//! What:
//!  Controls of the structural marks and the two shape questions.
//! Why:
//!  Three of the rule's branches are gated on one mark,
//!  and the other two are shape questions on their own;
//!  a mark read too easily lets a name through that the lint rule refuses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(hasSpecificityMarker({ description: 'fix/gh009', words: ['fix', 'gh009'] })).toBe(true);
//! ```

/// The readings this control covers.
use super::{
    all_alphabetic_words_uppercase,
    ends_verb_like,
    has_digit,
    has_specificity_marker,
    has_uppercase,
    is_bare_camel_identifier,
};
use crate::running_every_check_in_order::the_built_in_policies::name_description_words::split_description_words;

/// A capital letter and a digit are marks of their own.
#[test]
fn a_capital_and_a_digit_are_marks() {
    assert!(has_uppercase("bench/fs-B",));
    assert!(!has_uppercase("bench/fs-b",));
    assert!(has_digit("merge-review7",));
    assert!(!has_digit("translation-repair",));
}

/// A dot,
/// an underscore and a long word with no vowel are marks,
/// and plain words are not.
#[test]
fn a_dot_an_underscore_and_a_vowel_free_token_are_marks() {
    for (name, marked) in [
        ("fix/log.jsonl", true),
        ("fix/NO_REFS", true),
        ("fix/crypt-input", true),
        ("fix/translation-repair", false),
        ("feat/parse-the-config-file", false),
        // `crypt` is five characters and holds no vowel, which is what makes it a mark.
        ("fix/the-glyph-file", true),
        // Four characters is the shortest such token; three is prose.
        ("fix/the-bcr-file", false),
    ] {
        assert_eq!(
            has_specificity_marker(name, split_description_words(name,).as_slice(),),
            marked,
            "{name}"
        );
    }
}

/// One camel-case identifier with no separator reads like code,
/// and a name with a separator does not.
#[test]
fn one_camel_identifier_is_a_code_name() {
    for (name, bare) in [
        ("runWithContext", true),
        ("feat/runWithContext", false),
        ("run-with-context", false),
        ("main", false),
        ("githubTokenExpired", true),
    ] {
        assert_eq!(
            is_bare_camel_identifier(name, split_description_words(name,).as_slice(),),
            bare,
            "{name}"
        );
    }
}

/// A word ends like an event in `ed` or `ing`,
/// whatever its case.
#[test]
fn an_event_ending_is_a_past_tense_or_continuous_suffix() {
    for (word, event) in [
        ("expired", true),
        ("pending", true),
        ("Expired", true),
        ("PENDING", true),
        ("value", false),
        ("feat", false),
    ] {
        assert_eq!(ends_verb_like(word,), event, "{word}");
    }
}

/// A name whose every lettered word is in capitals reads like a constant,
/// and one word of digits changes nothing.
#[test]
fn only_letters_decide_the_capitals_question() {
    assert!(all_alphabetic_words_uppercase(&[
        "NO".to_string(),
        "REFS".to_string()
    ],));
    assert!(all_alphabetic_words_uppercase(&[
        "STATE".to_string(),
        "304".to_string()
    ],));
    assert!(!all_alphabetic_words_uppercase(&[
        "HTTP".to_string(),
        "304".to_string(),
        "modified".to_string()
    ],));
    // A name of digits alone holds no letter, so it answers no.
    assert!(!all_alphabetic_words_uppercase(&["304".to_string()],));
}
