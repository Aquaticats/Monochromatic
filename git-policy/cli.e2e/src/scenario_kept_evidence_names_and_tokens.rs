//! What:
//!  Kept reference name recognition and attempt-token extraction from commit subjects.
//! Why:
//!  The phase-kill judgement accepts only numbered kept reference names
//!  and commits carrying exactly one allowed agent token.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './scenario-kept-reference-judge-fixture.ts'
//! ```

/// Import the kept namespace and rescue suffix constants.
/// What:
///     `KEPT_REFERENCE_NAMESPACE` is the kept prefix and `KEPT_REFERENCE_RESCUE_SUFFIX`
///     is the rescue suffix the wrapper writes.
/// Why:
///     Name recognition must use the same two constants the judgement declares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEPT_REFERENCE_NAMESPACE, KEPT_REFERENCE_RESCUE_SUFFIX } from './scenario-kept-reference-fixture.ts';
/// ```
use crate::scenario_kept_evidence_constants::{
    ATTEMPT_TOKEN_PREFIX,
    KEPT_REFERENCE_NAMESPACE,
    KEPT_REFERENCE_RESCUE_SUFFIX,
};

/// What:
///  Whether a reference name is one kept reference of the wrapper:
///  `refs/cli-git/kept/<number>` or its `-rescue` form.
/// Why:
///  A recovered reference with any other name is not a kept reference the wrapper wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isKeptReferenceName(name: string): boolean {
///   if (!name.startsWith(KEPT_REFERENCE_NAMESPACE)) return false;
///   const rest = name.slice(KEPT_REFERENCE_NAMESPACE.length);
///   if (rest === '' || rest.includes('/')) return false;
///   const digits = rest.endsWith(KEPT_REFERENCE_RESCUE_SUFFIX)
///     ? rest.slice(0, -KEPT_REFERENCE_RESCUE_SUFFIX.length) : rest;
///   if (digits === '') return false;
///   for (const character of digits) if (character < '0' || character > '9') return false;
///   return true;
/// }
/// ```
pub fn is_kept_reference_name(name: &str) -> bool {
    // What: Take the part after the kept namespace, or reject a foreign prefix.
    // Why: Only references under `refs/cli-git/kept/` belong to the kept family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!name.startsWith(KEPT_REFERENCE_NAMESPACE)) return false;
    // ```
    let rest: &str = match name.strip_prefix(KEPT_REFERENCE_NAMESPACE) {
        Some(stripped) => stripped,
        None => return false,
    };
    // What: Reject an empty batch segment or a nested path.
    // Why: The wrapper writes one direct segment after the namespace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rest === '' || rest.includes('/')) return false;
    // ```
    if rest.is_empty() || rest.contains('/') {
        return false;
    }
    // What: Remove the rescue suffix when it is present.
    // Why: Both the batch's own name and its rescue form are kept references.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digits = rest.endsWith(KEPT_REFERENCE_RESCUE_SUFFIX)
    //   ? rest.slice(0, -KEPT_REFERENCE_RESCUE_SUFFIX.length) : rest;
    // ```
    let digits: &str = match rest.strip_suffix(KEPT_REFERENCE_RESCUE_SUFFIX) {
        Some(own) => own,
        None => rest,
    };
    // What: Reject a rescue name with no batch digits.
    // Why: `-rescue` alone names no batch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (digits === '') return false;
    // ```
    if digits.is_empty() {
        return false;
    }
    // What: Require every byte of the batch segment to be an ASCII decimal digit.
    // Why: The TypeScript loop compares each character with the ASCII digit range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of digits) if (character < '0' || character > '9') return false;
    // ```
    return digits.bytes().all(|byte| return byte.is_ascii_digit());
}

/// What:
///  Every `[E2E-TOKEN-...]` marker in a commit subject,
///  in order.
/// Why:
///  Judgement reads the markers to require exactly one allowed agent token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function attemptTokensInSubject(subject: string): readonly string[] {
///   const found = [];
///   let cursor = 0;
///   while (cursor < subject.length) {
///     const open = subject.indexOf('[', cursor);
///     if (open === -1) break;
///     const contentStart = open + 1;
///     if (!subject.startsWith(ATTEMPT_TOKEN_PREFIX, contentStart)) { cursor = contentStart; continue; }
///     const close = subject.indexOf(']', contentStart);
///     if (close === -1) break;
///     found.push(subject.slice(contentStart, close));
///     cursor = close + 1;
///   }
///   return found;
/// }
/// ```
pub fn attempt_tokens_in_subject(subject: &str) -> Vec<String> {
    // What: Collect markers found by the left-to-right scan.
    // Why: The caller needs every marker in the order the subject carries them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found: string[] = [];
    // ```
    let mut found: Vec<String> = Vec::new();
    // What: Track where the scan resumes in the subject.
    // Why: Each match advances past its closing bracket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cursor = 0;
    // ```
    let mut cursor: usize = 0;
    // What: Scan until no further opening bracket remains.
    // Why: The loop ends at the end of the subject or a missing bracket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (cursor < subject.length) { ... }
    // ```
    while cursor < subject.len() {
        // What: Find the next opening bracket at or after the cursor.
        // Why: Every marker begins with `[`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open = subject.indexOf('[', cursor);
        // ```
        let open_offset: usize = match subject[cursor..].find('[') {
            Some(offset) => offset,
            None => break,
        };
        // What: Convert the relative offset into the subject index of the bracket.
        // Why: The marker content starts one byte later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open = cursor + openOffset;
        // ```
        let open: usize = cursor + open_offset;
        // What: Compute the first byte after the opening bracket.
        // Why: The token prefix must start there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const contentStart = open + 1;
        // ```
        let content_start: usize = open + 1;
        // What: Check whether the prefix starts at that position.
        // Why: A bracket without the prefix is skipped rather than ending the scan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!subject.startsWith(ATTEMPT_TOKEN_PREFIX, contentStart)) { cursor = contentStart; continue; }
        // ```
        if !subject
            .get(content_start..)
            .is_some_and(|remainder| return remainder.starts_with(ATTEMPT_TOKEN_PREFIX))
        {
            cursor = content_start;
            continue;
        }
        // What: Find the closing bracket after the token prefix.
        // Why: A marker with no closing bracket ends the scan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const close = subject.indexOf(']', contentStart);
        // ```
        let close_offset: usize = match subject[content_start..].find(']') {
            Some(offset) => offset,
            None => break,
        };
        // What: Convert the relative close offset into a subject index.
        // Why: The token is the slice between the two brackets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const close = contentStart + closeOffset;
        // ```
        let close: usize = content_start + close_offset;
        // What: Record the marker text without its brackets.
        // Why: Token comparison uses the text the marker encloses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // found.push(subject.slice(contentStart, close));
        // ```
        found.push(subject[content_start..close].to_owned());
        // What: Resume scanning after the closing bracket.
        // Why: Overlapping brackets inside a found marker are not rescanned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cursor = close + 1;
        // ```
        cursor = close + 1;
    }
    return found;
}

/// What:
///  Whether a commit subject carries exactly one attempt token and it is one of the allowed ones.
/// Why:
///  A missing token,
///  a foreign token,
///  an extra token or a mere prefix match must all fail the expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subjectCarriesOneOfAttemptTokens({ subject, tokens }) {
///   const found = attemptTokensInSubject(subject);
///   const [only] = found;
///   return found.length === 1 && only !== undefined && tokens.includes(only);
/// }
/// ```
pub fn subject_carries_one_of_attempt_tokens(
    subject: &str,
    tokens: &[String],
) -> bool {
    // What: Collect every marker the subject carries.
    // Why: Exactly one marker must stand in the subject.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = attemptTokensInSubject(subject);
    // ```
    let found: Vec<String> = attempt_tokens_in_subject(subject);
    // What: Require the scan to have found exactly one marker.
    // Why: A second marker means another attempt leaked into the message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found.length !== 1) return false;
    // ```
    if found.len() != 1 {
        return false;
    }
    // What: Take the only marker and check whether it is one of the allowed tokens.
    // Why: Prefix lookalikes and foreign tokens must not pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tokens.includes(only);
    // ```
    let only: &String = match found.first() {
        Some(token) => token,
        None => return false,
    };
    return tokens.iter().any(|allowed| return allowed == only);
}
