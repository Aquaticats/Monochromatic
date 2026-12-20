//! What:
//!  Controls for the closing-keyword rule:
//!  every keyword and reference form is refused with its sentence,
//!  `Refs #N` and an ordinary word before a number are accepted,
//!  quotations and code spans are refused under the stricter reading,
//!  and the scan is one linear pass.
//! Why:
//!  Issue 7124 was a quotation that closed issue 7120 on GitHub,
//!  so the rule must name the word and reference in a sentence a person understands and must not miss a form.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(closingKeywordInMessage(new TextEncoder().encode('Fixes #1'))?.sentence).toContain('Fixes');
//! ```

use super::*;

/// The message that carries a closing word before a number,
/// through every keyword.
const KEYWORDS: &[&str] = &[
    "close", "closes", "closed", "fix", "fixes", "fixed", "resolve", "resolves", "resolved",
];

/// Every documented keyword is refused and the sentence names the word,
/// the reference and `Refs #N`.
#[test]
fn every_closing_keyword_is_refused_with_its_sentence() {
    for keyword in KEYWORDS {
        // One message per keyword before the same reference.
        let message: String = format!("{keyword} #7120");
        // The rule answers with a refusal.
        let refusal: ClosingKeywordRefusal = closing_keyword_in_message(message.as_bytes())
            .expect("a closing keyword before a number is refused");
        // The word is kept as written.
        assert_eq!(refusal.keyword, *keyword);
        // The reference is kept as written.
        assert_eq!(refusal.reference, "#7120");
        // The sentence names the word.
        assert!(
            refusal.sentence.contains(format!("\"{keyword}\"").as_str()),
            "{}",
            refusal.sentence
        );
        // The sentence names the reference.
        assert!(
            refusal.sentence.contains("\"#7120\""),
            "{}",
            refusal.sentence
        );
        // The sentence names the valid form.
        assert!(
            refusal.sentence.contains("\"Refs #N\""),
            "{}",
            refusal.sentence
        );
        // The sentence also shows the number in the example.
        assert!(
            refusal.sentence.contains("\"Refs #7120\""),
            "{}",
            refusal.sentence
        );
    }
}

/// The example refusal pins the exact sentence a person reads for the issue's own quotation.
#[test]
fn the_sentence_names_the_word_reference_and_valid_form_in_plain_words() {
    // The exact sentence for the quotation that caused issue 7124.
    let refusal: ClosingKeywordRefusal =
        closing_keyword_in_message(b"Resolve #7120 - the git wrapper should handle this")
            .expect("refused");
    // The sentence is one a person understands without the repository rule.
    assert_eq!(
        refusal.sentence,
        "Commit message refused: the closing word \"Resolve\" before the issue reference \"#7120\" would close that issue on GitHub when this commit is merged into the default branch. Write \"Refs #N\" instead, for example \"Refs #7120\"."
    );
}

/// All three documented reference forms,
/// including a pull URL,
/// are refused.
#[test]
fn each_reference_form_is_refused() {
    // The same-repository number form.
    for reference in ["#10", "octo-org/octo-repo#100"] {
        // The sentence names this reference.
        let message: String = format!("Fixes {reference}");
        // The rule answers with a refusal.
        let refusal: ClosingKeywordRefusal =
            closing_keyword_in_message(message.as_bytes()).expect("reference refused");
        // The reference is exactly as written.
        assert_eq!(refusal.reference, reference);
        // The sentence names the valid form.
        assert!(
            refusal.sentence.contains("\"Refs #N\""),
            "{}",
            refusal.sentence
        );
    }
    // The issue and pull request link forms, with both schemes and the www host.
    for reference in [
        "https://github.com/octo-org/octo-repo/issues/100",
        "https://github.com/octo-org/octo-repo/pull/100",
        "http://github.com/octo-org/octo-repo/issues/42",
        "https://www.github.com/octo-org/octo-repo/issues/42",
    ] {
        // The sentence names this link.
        let message: String = format!("Closes {reference}");
        // The rule answers with a refusal.
        let refusal: ClosingKeywordRefusal =
            closing_keyword_in_message(message.as_bytes()).expect("link refused");
        // The reference is exactly the link.
        assert_eq!(refusal.reference, reference);
        // The sentence names the valid form.
        assert!(
            refusal.sentence.contains("\"Refs #N\""),
            "{}",
            refusal.sentence
        );
    }
}

/// Uppercase keywords,
/// an optional colon and a line break before the reference are refused.
#[test]
fn case_colon_and_whitespace_are_read_from_the_documentation() {
    // Every spelling of one keyword with a colon, uppercase, or a line break.
    for message in [
        "Closes: #10",
        "CLOSES #10",
        "CLOSES: #10",
        "fixes:\n#10",
        "\tFIXES #10",
        "Fixes#123",
    ] {
        // The rule finds each one.
        assert!(
            closing_keyword_in_message(message.as_bytes()).is_some(),
            "not refused: {message:?}"
        );
    }
}

/// `Refs #N` is accepted,
/// and a word that merely contains a keyword before a number is accepted.
#[test]
fn refs_and_words_that_only_contain_a_keyword_are_accepted() {
    // None of these closes an issue: `Refs` is not a keyword, and `prefix` only contains `fix`.
    for message in [
        "Refs #N",
        "Refs #7120",
        "prefix #123",
        "disclose #12",
        "unfixed #9",
        "the prefix is #123",
        "this fixes a bug in #123",
        "the fix for issue #5",
        "Fixes #notanumber",
    ] {
        // The rule accepts each message.
        assert_eq!(
            closing_keyword_in_message(message.as_bytes()),
            None,
            "wrongly refused: {message:?}"
        );
    }
}

/// The stricter reading refuses a keyword inside a quotation or a code span,
/// where the documentation is silent.
#[test]
fn quotation_and_code_span_are_refused_under_the_stricter_reading() {
    // A quotation and a Markdown code span are both refused.
    for message in [
        "The owner wrote \"Resolve #7120 - handle this\".",
        "The message said `Fixes #10` in code.",
        "> Resolve #7120",
    ] {
        // The rule refuses both.
        assert!(
            closing_keyword_in_message(message.as_bytes()).is_some(),
            "not refused: {message:?}"
        );
    }
}

/// The scan visits a large message once and finds a match at its very end.
#[test]
fn a_large_message_is_read_in_one_pass_and_a_match_at_its_end_is_found() {
    // A megabyte of non-matching prose before the one closing wording.
    let mut message: Vec<u8> = vec![b'x'; 1_000_000];
    // Separate the prose from the closing wording with a space.
    message.push(b' ');
    // Append the closing wording at the very end.
    message.extend_from_slice(b"Fixes #123");
    // The match is found at the end.
    let refusal: ClosingKeywordRefusal =
        closing_keyword_in_message(message.as_slice()).expect("the ending match is found");
    // The reference is the one at the end.
    assert_eq!(refusal.reference, "#123");
    // A megabyte of `prefix` before a number has no match and finishes the same one pass.
    let mut prose: Vec<u8> = b"prefix ".repeat(140_000);
    // Put a number after the prose, with no closing keyword.
    prose.extend_from_slice(b"#123");
    // The rule accepts the large non-matching message.
    assert_eq!(closing_keyword_in_message(prose.as_slice()), None);
}
