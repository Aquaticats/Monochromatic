//! What:
//!     Masks Google Cloud provider output by cutting a long text to its ends,
//!     masking links,
//!     addresses,
//!     identifiers,
//!     account names and tokens,
//!     and rewriting the project id to its short form.
//! Why:
//!     No provider identifier or address may reach a listing line or an error sentence,
//!     and the project id never appears whole in a message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/gcloud-command-masking.ts, mask-provider-identifiers.ts and command-output-excerpt.ts
//! ```

/// Characters quoted from each end of a long command output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const QUOTED_END_CHARACTERS = 1_000;
/// ```
const QUOTED_END_CHARACTERS: usize = 1_000;

/// Prefix of project resource paths whose project segment is rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROJECT_PATH_PREFIX = 'projects/';
/// ```
const PROJECT_PATH_PREFIX: &str = "projects/";

/// Prefix of mvm's own machine names,
/// which stay readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MVM_NAME_PREFIX = 'mvm-';
/// ```
const MVM_NAME_PREFIX: &str = "mvm-";

/// Shortest opaque token read as a provider identifier or token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OPAQUE_TOKEN_MIN_LENGTH = 32;
/// ```
const OPAQUE_TOKEN_MIN_LENGTH: usize = 32;

/// Shortest run of decimal digits read as a provider's numeric identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NUMERIC_IDENTIFIER_MIN_DIGITS = 10;
/// ```
const NUMERIC_IDENTIFIER_MIN_DIGITS: usize = 10;

/// Length of a 32-digit hexadecimal identifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEX_IDENTIFIER_LENGTH = 32;
/// ```
const HEX_IDENTIFIER_LENGTH: usize = 32;

/// Length of a hyphenated UUID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPHENATED_UUID_LENGTH = 36;
/// ```
const HYPHENATED_UUID_LENGTH: usize = 36;

/// Shorten a project id to its first two characters and an ellipsis.
/// What:
///     `pub(crate) fn short_project_form(project: &str) -> String` answers empty text for an empty id
///     and the first two characters followed by `...` otherwise.
///     Its sibling is the whole id a message must not print.
/// Why:
///     Today's messages name a project as `bl...`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortProjectForm(project: string): string { return project === '' ? '' : `${project.slice(0, 2)}...`; }
/// ```
pub(crate) fn short_project_form(project: &str) -> String {
    if project.is_empty() {
        return String::new();
    }
    // What: the first two characters of the id.
    // Why:  the masked form keeps them so a reader can tell projects apart.
    let head: String = project.chars().take(2).collect();
    return format!("{head}...");
}

/// Whether a character can appear in an opaque provider token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isOpaqueIdentifierChar = (c: string) => /[A-Za-z0-9._-]/.test(c);
/// ```
fn is_opaque_identifier_char(character: char) -> bool {
    return character.is_ascii_alphanumeric()
        || character == '-'
        || character == '_'
        || character == '.';
}

/// Whether a character separates words in command output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isTokenSeparator = (c: string) => ' \t\n\r"\x27(),;<>[]{}'.includes(c);
/// ```
fn is_token_separator(character: char) -> bool {
    return matches!(
        character,
        ' ' | '\t'
            | '\n'
            | '\r'
            | '"'
            | '\''
            | '('
            | ')'
            | ','
            | ';'
            | '<'
            | '>'
            | '['
            | ']'
            | '{'
            | '}'
    );
}

/// Whether a token has the four decimal groups of an IPv4 address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikeIpv4(token: string): boolean { ... }
/// ```
fn looks_like_ipv4(token: &str) -> bool {
    let groups: Vec<&str> = token.split('.').collect();
    if groups.len() != 4 {
        return false;
    }
    for group in groups {
        if group.is_empty() || group.len() > 3 {
            return false;
        }
        for character in group.chars() {
            if !character.is_ascii_digit() {
                return false;
            }
        }
    }
    return true;
}

/// Whether a token has the hexadecimal letters,
/// `::` or colon count of an IPv6 address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikeIpv6(token: string): boolean { ... }
/// ```
fn looks_like_ipv6(token: &str) -> bool {
    for character in token.chars() {
        let allowed: bool = character.is_ascii_hexdigit() || character == ':' || character == '.';
        if !allowed {
            return false;
        }
    }
    let colons: usize = token.matches(':').count();
    if colons < 2 {
        return false;
    }
    // What: whether the token carries a lower-case hexadecimal letter.
    // Why:  `::` and hexadecimal letters tell an IPv6 address from a clock time.
    let has_hex_letter: bool = token.chars().any(|character| {
        return ('a'..='f').contains(&character);
    });
    return token.contains("::") || has_hex_letter || colons >= 3;
}

/// Whether a token is a UUID or a 32-digit hexadecimal digest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikeUuid(token: string): boolean { return (token.length === 32 || token.length === 36) && /^[0-9a-fA-F-]+$/.test(token); }
/// ```
fn looks_like_uuid(token: &str) -> bool {
    if token.len() != HEX_IDENTIFIER_LENGTH && token.len() != HYPHENATED_UUID_LENGTH {
        return false;
    }
    for character in token.chars() {
        let allowed: bool = character.is_ascii_hexdigit() || character == '-';
        if !allowed {
            return false;
        }
    }
    return true;
}

/// Whether a token is a long run of decimal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikeNumericIdentifier(token: string): boolean { return token.length >= 10 && /^\d+$/.test(token); }
/// ```
fn looks_like_numeric_identifier(token: &str) -> bool {
    if token.len() < NUMERIC_IDENTIFIER_MIN_DIGITS {
        return false;
    }
    return token.chars().all(|character| {
        return character.is_ascii_digit();
    });
}

/// Whether a token is a long opaque identifier with a letter and a digit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksLikeOpaqueToken(token: string): boolean { ... }
/// ```
fn looks_like_opaque_token(token: &str) -> bool {
    if token.len() < OPAQUE_TOKEN_MIN_LENGTH {
        return false;
    }
    if token.starts_with(MVM_NAME_PREFIX) {
        return false;
    }
    // What: whether the token has at least one letter.
    // Why:  an all-digit token is a numeric identifier instead.
    let mut has_letter: bool = false;
    // What: whether the token has at least one digit.
    // Why:  a long word alone is not an opaque token.
    let mut has_digit: bool = false;
    for character in token.chars() {
        if !is_opaque_identifier_char(character) {
            return false;
        }
        if character.is_ascii_alphabetic() {
            has_letter = true;
        }
        if character.is_ascii_digit() {
            has_digit = true;
        }
    }
    return has_letter && has_digit;
}

/// Whether one token has a shape masked whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function looksMaskedWhole(token: string): boolean { ... }
/// ```
fn looks_masked_whole(token: &str) -> bool {
    return looks_like_ipv4(token)
        || looks_like_ipv6(token)
        || looks_like_uuid(token)
        || looks_like_numeric_identifier(token)
        || looks_like_opaque_token(token)
        || (token.contains('@') && token.contains('.'));
}

/// Rewrite one token,
/// masking it whole or replacing the project id inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rewriteToken(token: string, projectId: string): string { ... }
/// ```
fn rewrite_token(
    token: &str,
    project_id: &str,
) -> String {
    // What: the project id as written in today's output.
    // Why:  every occurrence of it is rewritten to its short form.
    let short: String = short_project_form(project_id);
    if token.starts_with(PROJECT_PATH_PREFIX) {
        // What: the path's segments after `projects/`.
        // Why:  the first segment is the project name when no id was known.
        let rest: &str = &token[PROJECT_PATH_PREFIX.len()..];
        if project_id.is_empty() {
            let mut parts = rest.split('/');
            let named: &str = parts.next().unwrap_or("");
            let rewritten_named: String = short_project_form(named);
            let mut rewritten: String = format!("{PROJECT_PATH_PREFIX}{rewritten_named}");
            for segment in parts {
                rewritten.push('/');
                rewritten.push_str(segment);
            }
            return rewritten;
        }
        return token.replace(project_id, short.as_str());
    }
    if looks_masked_whole(token) {
        return String::from("<masked>");
    }
    if project_id.is_empty() {
        return token.to_owned();
    }
    return token.replace(project_id, short.as_str());
}

/// Cut a masked text longer than two quoted ends to its beginning and end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function excerptOfCommandOutput(text: string): string { ... }
/// ```
fn excerpt_of_command_output(text: &str) -> String {
    let covered: usize = QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS;
    // What: the text's UTF-16 code units, as JavaScript's `string.length` counts them.
    // Why:  today's excerpt keeps that many units from each end.
    let units: Vec<u16> = text.encode_utf16().collect();
    if units.len() <= covered {
        return text.to_owned();
    }
    // What: the beginning of the masked text.
    // Why:  it is quoted whole before the left-out count.
    let beginning: String = String::from_utf16_lossy(&units[..QUOTED_END_CHARACTERS]);
    // What: the end of the masked text.
    // Why:  it is quoted whole after the left-out count.
    let end: String = String::from_utf16_lossy(&units[units.len() - QUOTED_END_CHARACTERS..]);
    // What: bytes quoted at both ends and bytes in the whole text.
    // Why:  today's message says how many bytes the middle lost.
    let quoted_bytes: usize = beginning.len() + end.len();
    let total_bytes: usize = text.len();
    return format!(
        "{beginning}\n[... {} of {total_bytes} bytes left out ...]\n{end}",
        total_bytes - quoted_bytes
    );
}

/// Mask a Google Cloud command's output for a message.
/// What:
///     `pub(crate) fn mask_gcloud_text(project: Option<&str>, text: &str) -> String` scans once,
///     masks URLs whole,
///     rewrites the project id,
///     masks every token with an address,
///     identifier,
///     email or long token shape,
///     and cuts a long text to its ends.
///     Its sibling is today's `maskGcloudText`.
/// Why:
///     No identifier,
/// address or whole project id may reach a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maskGcloudText({ project, text }: { project?: string; text: string }): string { ... }
/// ```
pub(crate) fn mask_gcloud_text(
    project: Option<&str>,
    text: &str,
) -> String {
    // What: the project id to rewrite, empty when the caller knew none.
    // Why:  today's masking leaves the project empty when no id is known.
    let project_id: &str = project.unwrap_or("");
    // What: the output pieces collected in order.
    // Why:  each piece is the original text, a rewritten token or a mask.
    let mut output: Vec<String> = Vec::new();
    // What: the scan cursor as a byte index in `text`.
    // Why:  every token starts and ends on character boundaries.
    let mut index: usize = 0;
    while index < text.len() {
        // What: the rest of the text from the cursor.
        // Why:  a URL is recognized by its leading scheme.
        let rest: &str = &text[index..];
        let url_start: bool = rest.starts_with("https://") || rest.starts_with("http://");
        if url_start {
            index += if rest.starts_with("https://") {
                "https://".len()
            } else {
                "http://".len()
            };
            // What: advance through every character until a token separator.
            // Why:  a URL is masked whole, including its path and query.
            while let Some(url_character) = text[index..].chars().next() {
                if is_token_separator(url_character) {
                    break;
                }
                index += url_character.len_utf8();
            }
            output.push(String::from("<masked>"));
            continue;
        }
        // What: the character at the scan cursor.
        // Why:  a separator stays as it is and everything else starts a token.
        let character: char = match text[index..].chars().next() {
            Some(found) => found,
            None => break,
        };
        if is_token_separator(character) {
            output.push(character.to_string());
            index += character.len_utf8();
            continue;
        }
        // What: where this token starts.
        // Why:  its slice is rewritten once its end is known.
        let token_start: usize = index;
        while index < text.len() {
            let next_character: char = match text[index..].chars().next() {
                Some(found) => found,
                None => break,
            };
            if is_token_separator(next_character) {
                break;
            }
            index += next_character.len_utf8();
        }
        // What: the complete token.
        // Why:  its shape decides what replaces it.
        let token: &str = &text[token_start..index];
        output.push(rewrite_token(token, project_id));
    }
    // What: all pieces joined into one text.
    // Why:  the excerpt judges and cuts the masked whole.
    let joined: String = output.concat();
    return excerpt_of_command_output(joined.as_str());
}
