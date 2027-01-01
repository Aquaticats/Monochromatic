//! What:
//!     Finds the handle and number a provider gives a project or an account.
//! Why:
//!     Both are things a provider could bill,
//!     and a number counts only beside the word that names a project or an account.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // branch-scan-projects-and-accounts.ts
//! ```

/// What:
///     Digit testing and word reading from the shared character module.
/// Why:
///     Account handles and named numbers are read from words and digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isAsciiDigit, tokensIn } from './branch-scan-characters.ts';
/// ```
use crate::characters::{
    is_ascii_digit,
    tokens_in,
};

/// What:
///     The words a line names a project,
///     account or tenant with.
/// Why:
///     A number is read only where one of these words stands just in front of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROJECT_OR_ACCOUNT_WORDS = new Set(['account', 'project', ...]);
/// ```
const PROJECT_OR_ACCOUNT_WORDS: [&str; 9] = [
    "account",
    "accounts",
    "nic",
    "organisation",
    "organization",
    "project",
    "projects",
    "tenant",
    "tenants",
];

/// What:
///     Whether one word names a project,
///     an account or a tenant.
/// Why:
///     The same word starts the search for a handle or a named number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isAProjectOrAccountWord('Project'); // true
/// ```
fn is_a_project_or_account_word(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    return PROJECT_OR_ACCOUNT_WORDS.contains(&lower.as_str());
}

/// What:
///     Whether a line names a project,
///     an account or a tenant in words.
/// Why:
///     Thirty-two hexadecimal digits beside one of these words name a billable project.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsAProjectOrAccountWord(`the account number ${number} billed it`);
/// ```
pub fn holds_a_project_or_account_word(line: &str) -> bool {
    for token in tokens_in(line).iter() {
        if is_a_project_or_account_word(token.text) {
            return true;
        }
    }
    return false;
}

/// What:
///     Whether a word is an account handle:
///     two lowercase letters,
///     four to six digits and the provider's name joined by hyphens.
/// Why:
///     The handle is the provider's own shape and can bill a project or account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// looksLikeAnAccountHandle({ text: handle });
/// ```
fn looks_like_an_account_handle(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    if parts.len() != 3 {
        return false;
    }
    let letters_part = parts[0];
    let number_part = parts[1];
    let end_part = parts[2];
    if letters_part.len() != 2 {
        return false;
    }
    for byte in letters_part.bytes() {
        if !byte.is_ascii_lowercase() {
            return false;
        }
    }
    if number_part.len() < 4 || number_part.len() > 6 {
        return false;
    }
    for byte in number_part.bytes() {
        if !is_ascii_digit(byte) {
            return false;
        }
    }
    return end_part == "ovh";
}

/// What:
///     Whether a word is a number long enough to be a project's or an account's.
/// Why:
///     Such a number counts only beside the word that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// looksLikeAnAccountNumber({ text: '7654321' }); // true
/// ```
fn looks_like_an_account_number(text: &str) -> bool {
    if text.len() < 5 {
        return false;
    }
    for byte in text.bytes() {
        if !is_ascii_digit(byte) {
            return false;
        }
    }
    return true;
}

/// What:
///     Whether a line's words name a number by a project or account word.
/// Why:
///     A count printed far from that word is not an account's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsANumberNamedByAWord({ tokens });
/// ```
fn holds_a_number_named_by_a_word(tokens: &[crate::characters::Token<'_>]) -> bool {
    for (index, token) in tokens.iter().enumerate() {
        if !is_a_project_or_account_word(token.text) {
            continue;
        }
        for offset in 1..=2 {
            let candidate = match tokens.get(index + offset) {
                Some(found) => found,
                None => break,
            };
            if looks_like_an_account_number(candidate.text) {
                return true;
            }
        }
    }
    return false;
}

/// What:
///     Whether a line holds a project's or an account's handle or named number.
/// Why:
///     The scan reports both as one class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdsAProjectOrAccountShape(`the account ${handle} billed it`);
/// ```
pub fn holds_a_project_or_account_shape(line: &str) -> bool {
    let tokens = tokens_in(line);
    for token in tokens.as_slice() {
        if looks_like_an_account_handle(token.text) {
            return true;
        }
    }
    return holds_a_number_named_by_a_word(tokens.as_slice());
}
