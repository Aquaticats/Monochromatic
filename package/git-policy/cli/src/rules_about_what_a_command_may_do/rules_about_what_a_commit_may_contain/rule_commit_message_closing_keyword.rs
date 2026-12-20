//! What:
//!  The rule that refuses a commit or merge message whose closing word stands
//!  before an issue reference,
//!  wherever in the message it stands.
//! Why:
//!  GitHub closes an issue when a commit that reaches the default branch says `Fixes #1`,
//!  and a quotation of an instruction can carry that wording by accident
//!  (issue 7124).
//!  The rule reads the final message in one pass and reports the word,
//!  the reference and the form to write instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refusal = closingKeywordInMessage(message);
//! if (refusal !== undefined) throw new Error(refusal.sentence);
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
///  The fixed-transform name a refused commit message reports under.
///  `&str` is borrowed text baked into the program.
/// Why:
///  The event names the rule that stopped the commit,
///  as the commit-only transform does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLOSING_KEYWORD_CORE = 'commit-message';
/// ```
pub(crate) const CLOSING_KEYWORD_CORE: &str = "commit-message";

/// What:
///  The code of one refused closing keyword.
///  `&str` is borrowed text baked into the program.
/// Why:
///  A reader of the commit timing record can tell this refusal from another one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLOSING_KEYWORD_CODE = 'closing-keyword';
/// ```
pub(crate) const CLOSING_KEYWORD_CODE: &str = "closing-keyword";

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
///  One refused closing wording:
///  the word,
///  the reference and the sentence a person reads.
///  `String` owns each text because the sentence outlives the message slice it was made from.
/// Why:
///  The caller reports the sentence and tests pin each of its three named parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClosingKeywordRefusal = { keyword: string; reference: string; number: string; sentence: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ClosingKeywordRefusal {
    /// The closing word as the message spells it,
    /// case included.
    pub(crate) keyword: String,
    /// The issue reference as the message spells it.
    pub(crate) reference: String,
    /// The digits of the issue number,
    /// for the example `Refs #N` sentence.
    pub(crate) number: String,
    /// The sentence a person reads when the commit is refused.
    pub(crate) sentence: String,
}

/// What:
///  The sentence that names the closing word,
///  the issue reference and `Refs #N`.
///  `String` owns the sentence;
///  `&str` borrows the pieces placed into it.
/// Why:
///  A person who has never read the repository rule still learns what was refused and what to write instead (rule `DGT`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentenceFor = ({ keyword, reference, number }) =>
///   `Commit message refused: the closing word "${keyword}" before the issue reference "${reference}" would close that issue on GitHub when this commit is merged into the default branch. Write "Refs #N" instead, for example "Refs #${number}".`;
/// ```
fn sentence_for(
    keyword: &str,
    reference: &str,
    number: &str,
) -> String {
    return format!(
        "Commit message refused: the closing word \"{keyword}\" before the issue reference \"{reference}\" would close that issue on GitHub when this commit is merged into the default branch. Write \"Refs #N\" instead, for example \"Refs #{number}\"."
    );
}

/// What:
///  The first closing keyword before an issue reference in a commit or merge message,
///  or nothing.
///  `&[u8]` borrows the message bytes so a merge message that is not UTF-8 is read too;
///  `Option<ClosingKeywordRefusal>` is "a refusal or nothing".
/// Why:
///  GitHub's documentation lists the keywords,
///  allows case and an optional colon,
///  and gives three reference forms;
///  it is silent on whether a code span suppresses a keyword,
///  so the stricter reading refuses one inside backticks or a quotation as well.
///  The loop visits each byte once
///  and tries a fixed list of keywords and bounded reference shapes,
///  with no backtracking pattern.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function closingKeywordInMessage(message: Uint8Array): ClosingKeywordRefusal | undefined {
///   for (let at = 0; at < message.length; at++) { ... }
///   return undefined;
/// }
/// ```
pub(crate) fn closing_keyword_in_message(message: &[u8]) -> Option<ClosingKeywordRefusal> {
    // Visit every byte position once; the work after a position is bounded by the fixed keyword list.
    for at in 0..message.len() {
        // A keyword must start a word, so `prefix` and `disclose` are not keywords.
        if at > 0 && is_word_byte(message[at - 1]) {
            continue;
        }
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
            // Build the plain sentence once.
            let sentence: String = sentence_for(
                written_keyword.as_str(),
                written_reference.as_str(),
                number.as_str(),
            );
            // `Some(...)` wraps the refusal in the present variant of `Option`.
            return Some(ClosingKeywordRefusal {
                keyword: written_keyword,
                reference: written_reference,
                number,
                sentence,
            });
        }
    }
    // `None` is the absent variant of `Option`: no closing wording stands before an issue reference.
    return None;
}

/// What:
///  The refusal sentence of a message,
///  or nothing when the message is allowed.
///  `Option<String>` is "a sentence or nothing".
/// Why:
///  Every route that checks a message wants the same sentence and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const closingKeywordRefusal = (message: Uint8Array): string | undefined =>
///   closingKeywordInMessage(message)?.sentence;
/// ```
pub(crate) fn closing_keyword_refusal(message: &[u8]) -> Option<String> {
    // `if let Some(...)` reads the sentence from a match and leaves nothing for no match.
    if let Some(found) = closing_keyword_in_message(message) {
        return Some(found.sentence);
    }
    // `None` is the absent variant of `Option`: the message is allowed.
    return None;
}

/// Scenario and boundary controls stay out of the release executable.
#[cfg(test)]
#[path = "rule_commit_message_closing_keyword_tests.rs"]
mod tests;
