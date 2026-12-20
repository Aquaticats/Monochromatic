//! What:
//!  Controls for the closing-keyword rule:
//!  every keyword and reference form warns with its sentence,
//!  `Refs #N` and an ordinary word before a number warn nothing,
//!  quotations and code spans warn under the stricter reading,
//!  the warning count equals the closing words before references,
//!  and the scan is one linear pass.
//! Why:
//!  Issue 7124 was a quotation that closed issue 7120 on GitHub,
//!  so the rule must name the word and reference in a sentence a person understands and must not miss a form or a repeat.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(closingKeywordWarningsInMessage(new TextEncoder().encode('Fixes #1'))[0].sentence).toContain('Fixes');
//! ```

use super::*;

/// The message that carries a closing word before a number,
/// through every keyword.
const KEYWORDS: &[&str] = &[
    "close", "closes", "closed", "fix", "fixes", "fixed", "resolve", "resolves", "resolved",
];

/// Every documented keyword warns and the sentence names the word,
/// the reference and `Refs #N`.
#[test]
fn every_closing_keyword_warns_with_its_sentence() {
    for keyword in KEYWORDS {
        // One message per keyword before the same reference.
        let message: String = format!("{keyword} #7120");
        // The rule answers with one warning.
        let found: Vec<ClosingKeywordWarning> =
            closing_keyword_warnings_in_message(message.as_bytes());
        assert_eq!(found.len(), 1, "{message}");
        // The word is kept as written.
        assert_eq!(found[0].keyword, *keyword);
        // The reference is kept as written.
        assert_eq!(found[0].reference, "#7120");
        // The sentence names the word.
        assert!(
            found[0]
                .sentence
                .contains(format!("\"{keyword}\"").as_str()),
            "{}",
            found[0].sentence
        );
        // The sentence names the reference.
        assert!(
            found[0].sentence.contains("\"#7120\""),
            "{}",
            found[0].sentence
        );
        // The sentence names the valid form.
        assert!(
            found[0].sentence.contains("\"Refs #N\""),
            "{}",
            found[0].sentence
        );
        // The sentence also shows the number in the example.
        assert!(
            found[0].sentence.contains("\"Refs #7120\""),
            "{}",
            found[0].sentence
        );
        // The sentence no longer says the message is refused.
        assert!(
            !found[0].sentence.contains("refused"),
            "{}",
            found[0].sentence
        );
    }
}

/// The example warning pins the exact sentence a person reads for the issue's own quotation.
#[test]
fn the_sentence_names_the_word_reference_and_valid_form_in_plain_words() {
    // The exact sentence for the quotation that caused issue 7124.
    let found: Vec<ClosingKeywordWarning> =
        closing_keyword_warnings_in_message(b"Resolve #7120 - the git wrapper should handle this");
    assert_eq!(found.len(), 1);
    // The sentence is one a person understands without the repository rule.
    assert_eq!(
        found[0].sentence,
        "The closing word \"Resolve\" before the issue reference \"#7120\" will close that issue on GitHub when this commit reaches the default branch. To name the issue without closing it, write \"Refs #N\", for example \"Refs #7120\"."
    );
}

/// All three documented reference forms,
/// including a pull URL,
/// warn.
#[test]
fn each_reference_form_warns() {
    // The same-repository number form.
    for reference in ["#10", "octo-org/octo-repo#100"] {
        // The sentence names this reference.
        let message: String = format!("Fixes {reference}");
        // The rule answers with one warning.
        let found: Vec<ClosingKeywordWarning> =
            closing_keyword_warnings_in_message(message.as_bytes());
        assert_eq!(found.len(), 1, "{message}");
        // The reference is exactly as written.
        assert_eq!(found[0].reference, reference);
        // The sentence names the valid form.
        assert!(
            found[0].sentence.contains("\"Refs #N\""),
            "{}",
            found[0].sentence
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
        // The rule answers with one warning.
        let found: Vec<ClosingKeywordWarning> =
            closing_keyword_warnings_in_message(message.as_bytes());
        assert_eq!(found.len(), 1, "{message}");
        // The reference is exactly the link.
        assert_eq!(found[0].reference, reference);
        // The sentence names the valid form.
        assert!(
            found[0].sentence.contains("\"Refs #N\""),
            "{}",
            found[0].sentence
        );
    }
}

/// Uppercase keywords,
/// an optional colon and a line break before the reference warn.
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
            !closing_keyword_warnings_in_message(message.as_bytes()).is_empty(),
            "no warning: {message:?}"
        );
    }
}

/// `Refs #N` warns nothing,
/// and a word that merely contains a keyword before a number warns nothing.
#[test]
fn refs_and_words_that_only_contain_a_keyword_warn_nothing() {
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
        // The rule warns nothing.
        assert!(
            closing_keyword_warnings_in_message(message.as_bytes()).is_empty(),
            "wrongly warned: {message:?}"
        );
    }
}

/// The stricter reading warns a keyword inside a quotation or a code span,
/// where the documentation is silent.
#[test]
fn quotation_and_code_span_warn_under_the_stricter_reading() {
    // A quotation and a Markdown code span are both warned.
    for message in [
        "The owner wrote \"Resolve #7120 - handle this\".",
        "The message said `Fixes #10` in code.",
        "> Resolve #7120",
    ] {
        // The rule warns both.
        assert!(
            !closing_keyword_warnings_in_message(message.as_bytes()).is_empty(),
            "no warning: {message:?}"
        );
    }
}

/// The warning count equals the count of closing words before references.
#[test]
fn the_warning_count_equals_the_count_of_closing_words_before_references() {
    // Two keywords before references and one ordinary use of the word, and the repeats are separate warnings.
    let message: &[u8] = b"Fixes #1 and closes #2; the fix for issue #3, then Fixes #4 again, and Fixes #1 once more.";
    let found: Vec<ClosingKeywordWarning> = closing_keyword_warnings_in_message(message);
    assert_eq!(found.len(), 4, "{found:?}");
    assert_eq!(found[0].reference, "#1");
    assert_eq!(found[1].reference, "#2");
    assert_eq!(found[2].reference, "#4");
    assert_eq!(found[3].reference, "#1");
    // The same closing word twice before two references is two warnings.
    let repeated: Vec<ClosingKeywordWarning> =
        closing_keyword_warnings_in_message(b"Resolve #7 Resolve #8");
    assert_eq!(repeated.len(), 2);
    // A message with no closing wording has no warning.
    assert!(
        closing_keyword_warning_sentences(b"Refs #7 and the prefix is #8")
            .is_empty()
    );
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
    let found: Vec<ClosingKeywordWarning> =
        closing_keyword_warnings_in_message(message.as_slice());
    assert_eq!(found.len(), 1);
    // The reference is the one at the end.
    assert_eq!(found[0].reference, "#123");
    // A megabyte of `prefix` before a number has no match and finishes the same one pass.
    let mut prose: Vec<u8> = b"prefix ".repeat(140_000);
    // Put a number after the prose, with no closing keyword.
    prose.extend_from_slice(b"#123");
    // The rule warns nothing for the large non-matching message.
    assert!(closing_keyword_warnings_in_message(prose.as_slice()).is_empty());
}
