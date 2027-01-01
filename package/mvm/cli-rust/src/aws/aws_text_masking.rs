//! What:
//!     Masks Amazon identifiers,
//!     account numbers,
//!     ARNs,
//!     access key ids,
//!     sign-in hosts and tokens in text a person reads,
//!     and words a profile name safely in a command.
//! Why:
//!     No account number,
//!     ARN,
//!     access key or token may reach a listing failure line or a log.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/aws/masking.ts and failure.ts profileWords
//! ```

/// Import JavaScript's own whitespace trim.
/// What:
///     `trim_javascript` removes the whitespace `String.prototype.trim` removes from both ends.
///     Its sibling `str::trim` follows Unicode White_Space and differs at two code points.
/// Why:
///     Today's masking trims each output line with JavaScript's trim before joining them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: line.trim().
/// ```
use monochromatic_javascript_text::trim_javascript;

/// Import the shared token separator and excerpt helpers.
/// What:
///     `is_token_separator` ends one token and `excerpt_of_command_output` cuts a long text to its two ends.
///     Their sibling is the AWS-specific token rewriting this module adds.
/// Why:
///     Amazon's masking splits tokens and bounds output exactly as every provider's masking does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { excerptOfCommandOutput } from './command-output-excerpt.ts';
/// import { isTokenSeparator } from './mask-provider-identifiers.ts';
/// ```
use crate::reading_words_and_printing::masking_addresses_and_identifiers::{
    excerpt_of_command_output,
    is_token_separator,
};

/// Import the provider-wide token shape checks.
/// What:
///     `is_opaque_identifier_char` accepts one identifier character and `looks_masked_whole` spots address,
/// UUID,
/// numeric and opaque identifier shapes.
///     Their sibling is this module's AWS-specific token rewriting.
/// Why:
///     The shared checks keep Amazon's masking in step with the other providers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isOpaqueIdentifierChar, looksMaskedWhole } from './mask-provider-identifiers.ts';
/// ```
use crate::reading_words_and_printing::masking_cloud_output::{
    is_opaque_identifier_char,
    looks_masked_whole,
};

/// Digits of an Amazon account number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCOUNT_NUMBER_DIGITS = 12;
/// ```
const ACCOUNT_NUMBER_DIGITS: usize = 12;

/// Characters of an access key id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCESS_KEY_ID_LENGTH = 20;
/// ```
const ACCESS_KEY_ID_LENGTH: usize = 20;

/// Fewest characters of an IAM principal id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRINCIPAL_ID_LENGTH = 16;
/// ```
const PRINCIPAL_ID_LENGTH: usize = 16;

/// Prefixes of IAM principal ids that name who is signed in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRINCIPAL_ID_PREFIXES = ['AIDA', 'AROA'];
/// ```
const PRINCIPAL_ID_PREFIXES: [&str; 2] = ["AIDA", "AROA"];

/// Host words that name an organization's sign-in page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGN_IN_HOST_WORDS = ['.awsapps.com', 'signin.aws', '.app.aws'];
/// ```
const SIGN_IN_HOST_WORDS: [&str; 3] = [".awsapps.com", "signin.aws", ".app.aws"];

/// Words before an encoded authorization failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENCODED_FAILURE_MARKER = 'Encoded authorization failure message:';
/// ```
const ENCODED_FAILURE_MARKER: &str = "Encoded authorization failure message:";

/// The profile variable name written when a profile name cannot stand in a command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AWS_PROFILE_ENV = 'MVM_AWS_PROFILE';
/// ```
const AWS_PROFILE_ENV: &str = "MVM_AWS_PROFILE";

/// Whether a token is an access key id,
/// long-lived or temporary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksLikeAccessKeyId = (token) => token.length >= 20 && (token.startsWith('AKIA') || token.startsWith('ASIA')) && token.toUpperCase() === token;
/// ```
fn looks_like_access_key_id(token: &str) -> bool {
    return token.len() >= ACCESS_KEY_ID_LENGTH
        && (token.starts_with("AKIA") || token.starts_with("ASIA"))
        && token.to_uppercase() == token;
}

/// Whether a token names who is signed in or a machine's public address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesAPerson = (token) => ...;
/// ```
fn names_a_person(token: &str) -> bool {
    let principal_prefix: bool = token.len() >= PRINCIPAL_ID_LENGTH
        && PRINCIPAL_ID_PREFIXES.iter().any(|prefix| {
            return token.starts_with(prefix);
        })
        && {
            let first: String = token.chars().take(PRINCIPAL_ID_LENGTH).collect();
            let upper: String = first.to_uppercase();
            return first == upper;
        };
    let sign_in_host: bool = SIGN_IN_HOST_WORDS.iter().any(|word| {
        return token.contains(word);
    });
    return principal_prefix
        || sign_in_host
        || (token.starts_with("ec2-") && token.contains(".amazonaws.com"));
}

/// Replace every run of exactly twelve digits with `<masked>`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutAccountNumbers = (token) => token.replace(/(?<!\d)\d{12}(?!\d)/g, '<masked>');
/// ```
pub(crate) fn without_account_numbers(token: &str) -> String {
    let characters: Vec<char> = token.chars().collect();
    let mut out: String = String::new();
    let mut index: usize = 0;
    while index < characters.len() {
        let character: char = characters[index];
        if !character.is_ascii_digit() {
            out.push(character);
            index += 1;
            continue;
        }
        let start: usize = index;
        while index < characters.len() && characters[index].is_ascii_digit() {
            index += 1;
        }
        let run_length: usize = index - start;
        if run_length == ACCOUNT_NUMBER_DIGITS {
            out.push_str("<masked>");
        } else {
            for digit in &characters[start..index] {
                out.push(*digit);
            }
        }
    }
    return out;
}

/// Rewrite one token of Amazon output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maskedAwsToken = (token) => ...;
/// ```
fn masked_aws_token(token: &str) -> String {
    if token.starts_with("arn:")
        || looks_like_access_key_id(token)
        || names_a_person(token)
        || looks_masked_whole(token)
    {
        return String::from("<masked>");
    }
    return without_account_numbers(token);
}

/// Make Amazon output safe to show:
/// one line with identifiers masked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maskAwsText(text: string): string { ... }
/// ```
pub(crate) fn mask_aws_text(text: &str) -> String {
    // What: where the encoded account of a refusal begins, or nothing.
    // Why:  everything after that marker is replaced by `<masked>`.
    let encoded: Option<usize> = text.find(ENCODED_FAILURE_MARKER);
    // What: the text that keeps the marker and hides what follows it.
    // Why:  Amazon's encoded authorization failure names the account and policy.
    let shown: String = match encoded {
        Some(index) => {
            let prefix: &str = &text[..index];
            format!("{prefix}{ENCODED_FAILURE_MARKER} <masked>")
        }
        None => text.to_owned(),
    };
    return mask_aws_lines(shown.as_str());
}

/// Mask one text's tokens and trim its lines into one space-joined line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maskAwsLines = (text) => excerptOfCommandOutput(maskProviderTokens({ rewriteToken: maskedAwsToken, text }).split('\n').map(l => l.trim()).filter(l => l !== '').join(' '));
/// ```
fn mask_aws_lines(text: &str) -> String {
    let masked: String = mask_provider_tokens(text);
    let mut lines: Vec<String> = Vec::new();
    for line in masked.split('\n') {
        let trimmed: &str = trim_javascript(line);
        if trimmed.is_empty() {
            continue;
        }
        lines.push(trimmed.to_owned());
    }
    return excerpt_of_command_output(lines.join(" ").as_str());
}

/// Mask URLs and tokens across one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const maskProviderTokens = (text) => ...;
/// ```
fn mask_provider_tokens(text: &str) -> String {
    let mut out: String = String::new();
    let mut index: usize = 0;
    while index < text.len() {
        let rest: &str = &text[index..];
        let url_start: bool = rest.starts_with("https://") || rest.starts_with("http://");
        if url_start {
            index += if rest.starts_with("https://") { 8 } else { 7 };
            while let Some(character) = text[index..].chars().next() {
                if is_token_separator(character) {
                    break;
                }
                index += character.len_utf8();
            }
            out.push_str("<masked>");
            continue;
        }
        let Some(character) = text[index..].chars().next() else {
            break;
        };
        if is_token_separator(character) {
            out.push(character);
            index += character.len_utf8();
            continue;
        }
        let start: usize = index;
        while let Some(next_character) = text[index..].chars().next() {
            if is_token_separator(next_character) {
                break;
            }
            index += next_character.len_utf8();
        }
        let token: &str = &text[start..index];
        out.push_str(masked_aws_token(token).as_str());
    }
    return out;
}

/// How a profile name is written in a command a person types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function profileWords(profile: string): string { ... }
/// ```
pub(crate) fn profile_words(profile: &str) -> String {
    let plain: bool = without_account_numbers(profile) == profile
        && profile.chars().all(is_opaque_identifier_char);
    if plain {
        return format!(" --profile {profile}");
    }
    return format!(" --profile \"${AWS_PROFILE_ENV}\"");
}
