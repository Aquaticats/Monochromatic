//! Masking of provider-sensitive words in one recipe step's reported line.
//!
//! What:
//!  Machine names,
//!  account names,
//!  mail addresses,
//!  project ids,
//!  addresses and long identifiers
//!  become placeholders before a step's line reaches the task output or refusal.
//! Why:
//!  a branch check and a task log must carry the reason mvm gave and never the provider's identities.

/// Import the existing branch-output mask for machine names,
/// addresses and identifiers.
///
/// What:
///     `mask_machine_text` replaces two-letter-prefix machine names,
///     IPv4 addresses and long hex ids;
///     its sibling `mask_step_line` adds account and project shapes on top.
/// Why:
///     the task already owns one mask for those provider shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { maskMachineText } from './native-rented-branch-mask.ts';
/// ```
use crate::remote_branch_mask_text::mask_machine_text;

/// How many letters a project id keeps when it is shortened.
const PROJECT_SHORT_PREFIX_LETTERS: usize = 2;
/// What follows a shortened project id.
const PROJECT_SHORT_SUFFIX: &str = "...";
/// The placeholding word a masked secret becomes.
const MASKED_WORD: &str = "<masked>";
/// How many hyphens a project-id-shaped token carries at least.
const PROJECT_SHAPE_MIN_HYPHENS: usize = 2;
/// How many characters a project-id-shaped token carries at least.
const PROJECT_SHAPE_MIN_LENGTH: usize = 8;
/// How many characters a project id's last segment carries at least,
/// so a zone such as `us-central1-a` stays readable.
const PROJECT_SHAPE_MIN_LAST_SEGMENT: usize = 2;
/// How many decimal digits a numeric provider identifier carries at least.
const NUMERIC_IDENTIFIER_MIN_DIGITS: usize = 10;
/// How many hexadecimal digits a long provider identifier carries at least.
const HEX_IDENTIFIER_LENGTH: usize = 32;
/// How many hexadecimal and hyphen characters a hyphenated identifier carries.
const HYPHENATED_IDENTIFIER_LENGTH: usize = 36;
/// How many characters a long opaque provider token carries at least.
const OPAQUE_TOKEN_MIN_LENGTH: usize = 32;
/// The words that introduce a project value in a provider line.
const PROJECT_CONTEXT_WORDS: &[&str] = &["project", "projects", "--project"];
/// The words that introduce an account or login value in a provider line.
const ACCOUNT_CONTEXT_WORDS: &[&str] = &[
    "account",
    "accounts",
    "user",
    "users",
    "login",
    "--account",
    "--user",
    "--login",
];
/// The characters that separate tokens in a provider line.
const TOKEN_SEPARATORS: &[char] = &[
    ' ', '\t', '\n', '\r', '"', '\'', '(', ')', ',', ';', '<', '>', '[', ']', '{', '}',
];

/// Mask one recipe line with the machine's prefix,
/// the provider's sensitive shapes and the step machine's own name.
///
/// What:
///     `fn mask_step_line` applies the branch mask,
///     replaces the exact machine name and masks provider identities.
/// Why:
///     the task output and refusal quote mvm's lines without leaking identities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// maskStepLine(line, name) {
///   const masked = maskMachineText({ text: line, letters: name.slice(0, 2), testLetters: name.slice(0, 2) });
///   return maskProviderText(masked.replaceAll(name, '<machine>'));
/// }
/// ```
pub(crate) fn mask_step_line(
    line: &str,
    name: &str,
) -> String {
    let letters: String = name
        .chars()
        .take(PROJECT_SHORT_PREFIX_LETTERS)
        .collect();
    let without_machine: String = mask_machine_text(line, letters.as_str(), letters.as_str());
    let without_exact_name: String = if name.is_empty() {
        without_machine
    } else {
        without_machine.replace(name, "<machine>")
    };
    return mask_provider_text(without_exact_name.as_str());
}

/// Shorten one project id to its first two letters and an ellipsis.
///
/// What:
///     `fn short_project` keeps two leading characters and appends `...`.
/// Why:
///     mvm's own gcloud masking reduces a project id to its short form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// project.slice(0, 2) + '...'
/// ```
fn short_project(value: &str) -> String {
    let kept: String = value
        .chars()
        .take(PROJECT_SHORT_PREFIX_LETTERS)
        .collect();
    return format!("{kept}{PROJECT_SHORT_SUFFIX}");
}

/// Mask provider-sensitive words in one line of command output.
///
/// What:
///     `fn mask_provider_text` scans one line once and replaces URLs and shaped tokens.
/// Why:
///     the scan keeps ordinary words such as machine types,
///     zones and dates readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maskProviderText(text: string): string { /* one linear pass */ }
/// ```
fn mask_provider_text(text: &str) -> String {
    let mut output: String = String::new();
    let mut previous_word: String = String::new();
    let mut offset: usize = 0;
    while offset < text.len() {
        let rest: &str = &text[offset..];
        if rest.starts_with("http://") || rest.starts_with("https://") {
            let mut end: usize = offset;
            for character in rest.chars() {
                if TOKEN_SEPARATORS.contains(&character) {
                    break;
                }
                end += character.len_utf8();
            }
            output.push_str(MASKED_WORD);
            offset = end;
            previous_word.clear();
            continue;
        }
        let character: char = rest.chars().next().expect("nonempty rest has a char");
        if TOKEN_SEPARATORS.contains(&character) {
            output.push(character);
            offset += character.len_utf8();
            continue;
        }
        let start: usize = offset;
        while offset < text.len() {
            let next: char = text[offset..].chars().next().expect("offset holds text");
            if TOKEN_SEPARATORS.contains(&next) {
                break;
            }
            offset += next.len_utf8();
        }
        let token: &str = &text[start..offset];
        let masked: String = masked_token(token, previous_word.as_str());
        output.push_str(masked.as_str());
        previous_word = token
            .trim_matches(['.', ',', ';', ':', '!', '?'])
            .to_lowercase();
    }
    return output;
}

/// Mask one separated token according to its shape and the word before it.
///
/// What:
///     `fn masked_token` checks context assignments,
///     resource paths,
///     home folders,
///     mail addresses,
///     addresses and project shapes.
/// Why:
///     each provider identity has one recognisable spelling in mvm's output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maskedToken(token: string, previous: string): string { /* shape checks */ }
/// ```
fn masked_token(
    token: &str,
    previous_word: &str,
) -> String {
    if let Some((prefix, value)) = token.split_once('=') {
        let lowered: String = prefix.to_lowercase();
        if PROJECT_CONTEXT_WORDS.contains(&lowered.as_str()) {
            return format!("{prefix}={}", short_project(value));
        }
        if ACCOUNT_CONTEXT_WORDS.contains(&lowered.as_str()) {
            return format!("{prefix}={MASKED_WORD}");
        }
    }
    if let Some((prefix, value)) = token.split_once(':')
        && !prefix.is_empty()
        && !prefix
            .chars()
            .any(|character| return character.is_ascii_hexdigit() || character == '.')
    {
        let lowered: String = prefix.to_lowercase();
        if PROJECT_CONTEXT_WORDS.contains(&lowered.as_str()) {
            return format!("{prefix}:{}", short_project(value));
        }
        if ACCOUNT_CONTEXT_WORDS.contains(&lowered.as_str()) {
            return format!("{prefix}:{MASKED_WORD}");
        }
    }
    if PROJECT_CONTEXT_WORDS.contains(&previous_word) {
        return short_project(token.trim_matches(['.', ',', ';', ':', '!', '?']));
    }
    if ACCOUNT_CONTEXT_WORDS.contains(&previous_word) {
        return String::from(MASKED_WORD);
    }
    let trailing: &str = trailing_punctuation(token);
    let core: &str = &token[..token.len() - trailing.len()];
    if core.starts_with("projects/") {
        let rest: &str = &core["projects/".len()..];
        let project_end: usize = rest.find('/').unwrap_or(rest.len());
        let project: &str = &rest[..project_end];
        let remainder: &str = &rest[project_end..];
        return format!(
            "projects/{}{remainder}{trailing}",
            short_project(project)
        );
    }
    if core.starts_with("/home/") || core.starts_with("/Users/") {
        let prefix_length: usize = if core.starts_with("/home/") { 6 } else { 7 };
        let (prefix, rest): (&str, &str) = core.split_at(prefix_length);
        let account_end: usize = rest.find('/').unwrap_or(rest.len());
        let remainder: &str = &rest[account_end..];
        return format!("{prefix}{MASKED_WORD}{remainder}{trailing}");
    }
    if core.contains('@') {
        return String::from(MASKED_WORD);
    }
    if looks_like_ipv4(core) || looks_like_ipv6(core) || looks_like_identifier(core) {
        return format!("{MASKED_WORD}{trailing}");
    }
    if looks_like_project(core) {
        return format!("{}{trailing}", short_project(core));
    }
    return token.to_owned();
}

/// The trailing sentence punctuation of one token.
///
/// What:
///     `fn trailing_punctuation` returns the sentence marks at a token's end.
/// Why:
///     masking keeps the punctuation so the sentence still reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// token.slice(token.replace(/[.,;:!?]+$/, '').length)
/// ```
fn trailing_punctuation(token: &str) -> &str {
    let core_end: usize = token.trim_end_matches(['.', ',', ';', ':', '!', '?']).len();
    return &token[core_end..];
}

/// Whether one token has four decimal groups of an IPv4 address.
///
/// What:
///     `fn looks_like_ipv4` checks four dot-separated groups of at most three digits.
/// Why:
///     provider addresses must be masked while dates stay readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^\d{1,3}(?:\.\d{1,3}){3}$/.test(token)
/// ```
fn looks_like_ipv4(token: &str) -> bool {
    let groups: Vec<&str> = token.split('.').collect();
    if groups.len() != 4 {
        return false;
    }
    return groups.iter().all(|group| {
        return !group.is_empty()
            && group.len() <= 3
            && group
                .chars()
                .all(|character| return character.is_ascii_digit());
    });
}

/// Whether one token looks like an IPv6 address and not a clock time.
///
/// What:
///     `fn looks_like_ipv6` checks hex digits with colons and at least two colons.
/// Why:
///     provider IPv6 addresses must be masked while a clock time stays readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[0-9a-fA-F:.]+$/.test(token) && token.split(':').length >= 3
/// ```
fn looks_like_ipv6(token: &str) -> bool {
    if !token.chars().all(|character| {
        return character.is_ascii_hexdigit() || character == ':' || character == '.';
    }) {
        return false;
    }
    let colons: usize = token
        .chars()
        .filter(|character| return *character == ':')
        .count();
    if colons < 2 {
        return false;
    }
    let has_hex_letter: bool = token.chars().any(|character| {
        return character.is_ascii_hexdigit() && !character.is_ascii_digit();
    });
    return token.contains("::") || has_hex_letter || colons >= 3;
}

/// Whether one token looks like a UUID,
/// digest,
/// numeric identifier or long provider token.
///
/// What:
///     `fn looks_like_identifier` checks the long opaque shapes providers print.
/// Why:
///     provider resource ids must not travel in a task log or refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksLikeIdentifier = (token: string): boolean => /* long-id shapes */ false;
/// ```
fn looks_like_identifier(token: &str) -> bool {
    let length: usize = token.chars().count();
    if length >= HYPHENATED_IDENTIFIER_LENGTH
        && token
            .chars()
            .all(|character| return character.is_ascii_hexdigit() || character == '-')
    {
        return true;
    }
    if length >= HEX_IDENTIFIER_LENGTH
        && token
            .chars()
            .all(|character| return character.is_ascii_hexdigit())
    {
        return true;
    }
    if length >= NUMERIC_IDENTIFIER_MIN_DIGITS
        && token
            .chars()
            .all(|character| return character.is_ascii_digit())
    {
        return true;
    }
    if length >= OPAQUE_TOKEN_MIN_LENGTH
        && token.chars().all(|character| {
            return character.is_ascii_alphanumeric()
                || character == '-'
                || character == '_'
                || character == '.';
        })
    {
        return token
            .chars()
            .any(|character| return character.is_ascii_alphabetic())
            && token
                .chars()
                .any(|character| return character.is_ascii_digit());
    }
    return false;
}

/// Whether one token looks like a project id such as `blue-example-project`.
///
/// What:
///     `fn looks_like_project` checks lowercase hyphenated words with a named last segment.
/// Why:
///     a bare project id is shortened while machine types and zones stay readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[a-z0-9]+(?:-[a-z0-9]+){2,}$/.test(token)
/// ```
fn looks_like_project(token: &str) -> bool {
    let length: usize = token.chars().count();
    if length < PROJECT_SHAPE_MIN_LENGTH || token.starts_with("--") {
        return false;
    }
    if !token.chars().all(|character| {
        return character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || character == '-';
    }) {
        return false;
    }
    let hyphens: usize = token
        .chars()
        .filter(|character| return *character == '-')
        .count();
    let segments: Vec<&str> = token.split('-').collect();
    let last_has_name: bool = segments.last().is_some_and(|segment| {
        return segment.chars().count() >= PROJECT_SHAPE_MIN_LAST_SEGMENT;
    });
    return hyphens >= PROJECT_SHAPE_MIN_HYPHENS
        && last_has_name
        && segments.iter().all(|segment| {
            return segment
                .chars()
                .any(|character| return character.is_ascii_lowercase());
        });
}
