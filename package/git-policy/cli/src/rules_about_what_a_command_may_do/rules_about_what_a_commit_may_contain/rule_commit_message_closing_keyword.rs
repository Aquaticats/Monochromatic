//! What:
//!  The rule that warns about a commit or merge message whose closing word stands
//!  before an issue reference,
//!  wherever in the message it stands.
//! Why:
//!  GitHub closes an issue when a commit that reaches the default branch says `Fixes #1`,
//!  and a quotation of an instruction can carry that wording by accident
//!  (issue 7124).
//!  The rule reads the final message in one pass and reports every closing word,
//!  its reference and the form to write instead;
//!  the commit goes through and the sentences are printed as warnings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const warnings = closingKeywordWarningsInMessage(message);
//! for (const warning of warnings) warn(warning.sentence);
//! ```

/// What:
///  The byte readers that decide word boundaries and the three reference forms.
///  `super::commit_message_closing_keyword_reference` is the sibling module that owns them.
/// Why:
///  The rule stays under the code-line limit while every reference form is read in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWordByte, startsWithAsciiCaseInsensitive, referenceEndAt, numberEndingAt } from './commitMessageClosingKeywordReference.ts';
/// ```
use super::commit_message_closing_keyword_reference::{
    is_word_byte,
    number_ending_at,
    reference_end_at,
    starts_with_ascii_case_insensitive,
};

/// What:
///  The code one closing-keyword warning reports under.
///  `&str` is borrowed text baked into the program.
/// Why:
///  A reader of the warning event can tell this warning from another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLOSING_KEYWORD_WARNING_CODE = 'commit-message/closing-keyword-warning';
/// ```
pub(crate) const CLOSING_KEYWORD_WARNING_CODE: &str = "commit-message/closing-keyword-warning";

/// What:
///  GitHub's nine closing keywords,
///  longest first so a longer form is tried before its stem.
///  `&[&str]` borrows a fixed slice of text literals.
/// Why:
///  GitHub's "Linking a pull request to an issue" documentation lists exactly these words
///  and allows uppercase,
///  so matching is case-insensitive;
///  longest first keeps `closes` from being tried as `close` before its own longer keyword.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLOSING_KEYWORDS = ['resolves', 'resolved', 'resolve', 'closes', 'closed', 'fixes', 'fixed', 'close', 'fix'];
/// ```
const CLOSING_KEYWORDS: &[&str] = &[
    "resolves", "resolved", "resolve", "closes", "closed", "fixes", "fixed", "close", "fix",
];

/// What:
///  One closing wording found:
///  the word,
///  the reference and the sentence a person reads.
///  `String` owns each text because the sentence outlives the message slice it was made from.
/// Why:
///  The caller prints the sentence and tests pin each of its three named parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClosingKeywordWarning = { keyword: string; reference: string; number: string; sentence: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ClosingKeywordWarning {
    /// The closing word as the message spells it,
    /// case included.
    pub(crate) keyword: String,
    /// The issue reference as the message spells it.
    pub(crate) reference: String,
    /// The digits of the issue number,
    /// for the example `Refs #N` sentence.
    pub(crate) number: String,
    /// The sentence a person reads as the warning.
    pub(crate) sentence: String,
}

/// What:
///  The warning sentence that names the closing word,
///  the issue reference and `Refs #N`.
///  `String` owns the sentence;
///  `&str` borrows the pieces placed into it.
/// Why:
///  A person who has never read the repository rule still learns what will happen and what to write instead (rule `DGT`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentenceFor = ({ keyword, reference, number }) =>
///   `The closing word "${keyword}" before the issue reference "${reference}" will close that issue on GitHub when this commit reaches the default branch. To name the issue without closing it, write "Refs #N", for example "Refs #${number}".`;
/// ```
fn sentence_for(
    keyword: &str,
    reference: &str,
    number: &str,
) -> String {
    return format!(
        "The closing word \"{keyword}\" before the issue reference \"{reference}\" will close that issue on GitHub when this commit reaches the default branch. To name the issue without closing it, write \"Refs #N\", for example \"Refs #{number}\"."
    );
}

/// What:
///  Every closing keyword before an issue reference in a commit or merge message,
///  in the order they stand.
///  `&[u8]` borrows the message bytes so a merge message that is not UTF-8 is read too;
///  `Vec<ClosingKeywordWarning>` owns one warning for each closing word found.
/// Why:
///  GitHub's documentation lists the keywords,
///  allows case and an optional colon,
///  and gives three reference forms;
///  it is silent on whether a code span suppresses a keyword,
///  so the stricter reading warns inside backticks or a quotation as well.
///  The loop visits each byte once
///  and tries a fixed list of keywords and bounded reference shapes,
///  with no backtracking pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closingKeywordWarningsInMessage(message: Uint8Array): ClosingKeywordWarning[] {
///   const warnings = [];
///   for (let at = 0; at < message.length;) { ... warnings.push(warning); at = referenceEnd; ... }
///   return warnings;
/// }
/// ```
pub(crate) fn closing_keyword_warnings_in_message(
    message: &[u8]
) -> Vec<ClosingKeywordWarning> {
    // One warning for each closing word found, in the order the words stand.
    let mut warnings: Vec<ClosingKeywordWarning> = Vec::new();
    // Visit every byte position once; the work after a position is bounded by the fixed keyword list.
    let mut at: usize = 0;
    while at < message.len() {
        // A keyword must start a word, so `prefix` and `disclose` are not keywords.
        if at > 0 && is_word_byte(message[at - 1]) {
            at += 1;
            continue;
        }
        // The index just past the reference when this position found a warning.
        let mut matched: Option<usize> = None;
        // Try each documented keyword, longest first.
        for keyword in CLOSING_KEYWORDS {
            // Compare the keyword at this position without case.
            if !starts_with_ascii_case_insensitive(
                message.get(at..).unwrap_or(&[]),
                keyword.as_bytes(),
            ) {
                continue;
            }
            // The byte after the keyword must not continue a word.
            let after_keyword: usize = at + keyword.len();
            if after_keyword < message.len() && is_word_byte(message[after_keyword]) {
                continue;
            }
            // GitHub accepts a colon after the keyword.
            let mut after_separator: usize = after_keyword;
            if message.get(after_separator) == Some(&b':') {
                after_separator += 1;
            }
            // Whitespace separates the keyword or colon from the reference; strict reading allows any run, even empty.
            while after_separator < message.len() && message[after_separator].is_ascii_whitespace()
            {
                after_separator += 1;
            }
            // Read one of the three documented reference forms; none means this keyword is ordinary prose.
            let Some(reference_end): Option<usize> = reference_end_at(message, after_separator)
            else {
                continue;
            };
            // Copy the keyword as written for the sentence.
            let written_keyword: String =
                String::from_utf8_lossy(&message[at..after_keyword]).into_owned();
            // Copy the reference as written for the sentence.
            let written_reference: String =
                String::from_utf8_lossy(&message[after_separator..reference_end]).into_owned();
            // Read the number for the example sentence.
            let number: String = number_ending_at(message, reference_end);
            // Build the plain warning sentence once.
            let sentence: String = sentence_for(
                written_keyword.as_str(),
                written_reference.as_str(),
                number.as_str(),
            );
            // Keep this warning in the order the words stand.
            warnings.push(ClosingKeywordWarning {
                keyword: written_keyword,
                reference: written_reference,
                number,
                sentence,
            });
            // Go on past the reference so its bytes are not read as another keyword.
            matched = Some(reference_end);
            break;
        }
        // A match continues after its reference; any other position moves one byte on.
        at = matched.unwrap_or(at + 1);
    }
    // The list is empty when no closing wording stands before an issue reference.
    return warnings;
}

/// What:
///  The warning sentences of a message,
///  in the order the closing words stand.
///  `Vec<String>` owns one sentence for each closing word found.
/// Why:
///  Every route that checks a message prints the same sentences and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closingKeywordWarningSentences = (message: Uint8Array): string[] =>
///   closingKeywordWarningsInMessage(message).map((found) => found.sentence);
/// ```
pub(crate) fn closing_keyword_warning_sentences(message: &[u8]) -> Vec<String> {
    let mut sentences: Vec<String> = Vec::new();
    for found in closing_keyword_warnings_in_message(message) {
        sentences.push(found.sentence);
    }
    return sentences;
}

/// Scenario and boundary controls stay out of the release executable.
#[cfg(test)]
#[path = "rule_commit_message_closing_keyword_tests.rs"]
mod tests;
