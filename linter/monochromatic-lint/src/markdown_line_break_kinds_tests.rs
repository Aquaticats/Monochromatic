//! What:
//!  Controls for the two kinds of line break this crate never reports,
//!  and for the one copy of the 31 permitted words.
//! Why:
//!  A permitted kind is an owner's decision of 2026-11-28,
//!  so the words it names and the way a word is matched
//!  are the whole of what keeps a permitted break out of a finding,
//!  and the record's copy of the list must not drift from the crate's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe(permitted.name, () => { /* README copy, case, punctuation, quoting */ });
//! ```

/// Import the kind test and the list under test,
///  and the prose reader a quoted line is classified by.
use super::{
    PERMITTED_WORDS,
    ends_in_a_reported_kind,
    permitted,
    prose,
};

/// The sentence in `README.md` after which the permitted words are written,
///  one per line inside a `text` fence.
const README_SENTENCE: &str = "The permitted words:";

/// What:
///  The words the crate's `README.md` lists,
///  in order.
/// Why:
///  The record is the copy a reader meets,
///  and the test compares it with the constant rather than trusting either alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordedWords(readme: string): string[];
/// ```
fn recorded_words(readme: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::<String>::new();
    let mut seen_sentence: bool = false;
    let mut inside_fence: bool = false;
    for line in readme.lines() {
        let trimmed: &str = line.trim();
        if !seen_sentence {
            if trimmed == README_SENTENCE {
                seen_sentence = true;
            }
            continue;
        }
        if !inside_fence {
            if trimmed.starts_with("```") {
                inside_fence = true;
            }
            continue;
        }
        if trimmed.starts_with("```") {
            return words;
        }
        if !trimmed.is_empty() {
            words.push(String::from(trimmed));
        }
    }
    return words;
}

/// The record's copy of the list is the crate's,
///  in the same order and with the same count.
#[test]
fn the_words_the_record_lists_are_the_ones_this_crate_matches() {
    let recorded: Vec<String> = recorded_words(include_str!("../README.md"));
    let expected: Vec<String> = PERMITTED_WORDS
        .iter()
        .map(|word| return String::from(*word))
        .collect::<Vec<String>>();
    assert_eq!(
        recorded, expected,
        "README.md's list under \"{README_SENTENCE}\" differs from PERMITTED_WORDS"
    );
    assert_eq!(recorded.len(), PERMITTED_WORDS.len());
    // The count the record states in prose is the constant's own, so a new word moves both.
    let counted: String = format!(
        "the line after the break opens one of {} listed words.",
        PERMITTED_WORDS.len()
    );
    assert!(include_str!("../README.md").contains(&counted), "{counted}");
}

/// A break before a parenthesis is permitted.
/// The quoted break is the proposal's own,
/// at `.agents/skills/choosing-technology/SKILL.md` line 151.
#[test]
fn a_line_that_opens_a_parenthesis_is_permitted() {
    assert!(permitted("(not necessarily Haiku)"));
}

/// A break before a listed word is permitted.
/// The quotation is the proposal's own,
/// at `.agents/skills/css/SKILL.md` line 170.
#[test]
fn a_line_that_opens_a_listed_word_is_permitted() {
    assert!(permitted(
        "where the fallback represents the default user choice."
    ));
}

/// The match ignores case and the punctuation around the word,
///  as the survey that counted these breaks matched them.
#[test]
fn a_listed_word_is_matched_without_its_case_or_the_punctuation_around_it() {
    for line in [
        "And the runner writes the record.",
        "WHICH file holds it.",
        "\"though\" is not a sentence start.",
        "Via the same path.",
    ] {
        assert!(permitted(line), "{line}");
    }
}

/// A word that only begins like a listed one is reported,
///  because the survey compared the whole first token.
#[test]
fn a_word_that_only_begins_like_a_listed_word_is_reported() {
    for line in [
        "android is a platform.",
        "and-- is a dash after a word.",
        "thereby the same thing.",
        "that's the file.",
        "for- each item.",
        "Asides are prose.",
    ] {
        assert!(!permitted(line), "{line}");
    }
}

/// A line that opens a code span or an emphasis or a link or an image is reported,
///  and so is a line of ordinary prose.
#[test]
fn a_line_that_opens_a_span_a_link_an_image_or_prose_is_reported() {
    for line in [
        "`doc/troubleshooting/android-emulator-37-software-renderer-sigsegv.md`;",
        "*emphasised* words follow.",
        "_also emphasised_ words.",
        "~~struck~~ words.",
        "[RFC 8785 JSON Canonicalization Scheme](https://www.rfc-editor.org/rfc/rfc8785).",
        "![a screenshot](shot.png) follows.",
        "over breakpoints.",
    ] {
        assert!(!permitted(line), "{line}");
    }
}

/// A quoted continuation line is classed by its prose,
///  because the `>` is its container's syntax and not a word.
#[test]
fn a_quoted_line_is_classed_by_its_prose() {
    assert!(permitted("> or run it themselves."));
    assert!(permitted("> > (not necessarily Haiku)"));
    assert!(permitted("   >   and then the runner."));
    assert!(!permitted("> `keep/` holds them."));
    assert_eq!(prose("> >  the words  "), "the words");
}

/// A line before the break names a reported kind when it ends in a dash
///  or in a closing bracket or a quote,
///  which is what keeps a permitted kind from silencing it.
#[test]
fn a_line_before_the_break_names_a_reported_kind_at_its_dash_or_its_closer() {
    for line in [
        "The alternative --",
        "the em dash \u{2014}",
        "the en dash \u{2013}",
        "a closing bracket)",
        "a closing quote\"",
        "\u{201d}",
        "\u{203a}",
    ] {
        assert!(ends_in_a_reported_kind(line), "{line}");
    }
    for line in ["a plain word", "a spoken apostrophe", "a hyphen-", "  ", ""] {
        assert!(!ends_in_a_reported_kind(line), "{line}");
    }
}

/// A line holding only spacing names no kind.
#[test]
fn a_line_of_spacing_alone_names_no_kind() {
    assert!(!permitted(""));
    assert!(!permitted("   "));
    assert!(!permitted("> "));
}
