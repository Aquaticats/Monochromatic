//! What:
//!     Removing commit hashes and temporary machine names from a command line.
//! Why:
//!     Runs of the same command must share one record file whatever commits and machines they used.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! normalisedCommand({ commit, temporaryNames, words });
//! ```

/// What:
///     Length of the hexadecimal commit identity a record's job keeps.
/// Why:
///     The record file name is this many lowercase hexadecimal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const JOB_HASH_HEX_LENGTH = 16;
/// ```
pub(crate) const JOB_HASH_HEX_LENGTH: usize = 16;

/// What:
///     Shortest commit hash prefix treated as a commit named in a command.
/// Why:
///     A command may name the commit by its short seven-digit prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHORT_COMMIT_PREFIX_LENGTH = 7;
/// ```
pub(crate) const SHORT_COMMIT_PREFIX_LENGTH: usize = 7;

/// What:
///     Longest commit hash prefix tried before only the full hash is replaced.
/// Why:
///     Git's abbreviations are read up to this length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONG_COMMIT_PREFIX_LENGTH = 12;
/// ```
pub(crate) const LONG_COMMIT_PREFIX_LENGTH: usize = 12;

/// What:
///     Digits in a full Git object hash,
///     both SHA-1 and SHA-256 forms.
/// Why:
///     A whole 40 to 64 digit lowercase hexadecimal run is replaced by the placeholder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_COMMIT_HASH_MIN_LENGTH = 40;
/// ```
pub(crate) const FULL_COMMIT_HASH_MIN_LENGTH: usize = 40;

/// What:
///     Longest Git object hash spelling treated as a full commit hash.
/// Why:
///     Both SHA-1 and SHA-256 hashes are recognized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_COMMIT_HASH_MAX_LENGTH = 64;
/// ```
pub(crate) const FULL_COMMIT_HASH_MAX_LENGTH: usize = 64;

/// What:
///     Placeholder a normalized command carries where a commit hash stood.
/// Why:
///     Runs of the same command at different commits share one job key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMIT_PLACEHOLDER = '<commit>';
/// ```
pub const COMMIT_PLACEHOLDER: &str = "<commit>";

/// What:
///     Placeholder a normalized command carries where a temporary machine name stood.
/// Why:
///     Runs of the same command on different machines share one job key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MACHINE_PLACEHOLDER = '<machine>';
/// ```
pub const MACHINE_PLACEHOLDER: &str = "<machine>";

/// What:
///     Whether one character is excluded beside a whole-token match.
/// Why:
///     The token boundaries in the TypeScript patterns exclude ASCII letters,
///     digits,
///     underscore and hyphen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[A-Za-z0-9_-]/.test(character);
/// ```
fn is_token_boundary_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '_' || character == '-';
}

/// What:
///     Whether one character is a JavaScript regular-expression word character.
/// Why:
///     `\b` in the generated machine-name pattern splits on these characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[A-Za-z0-9_]/.test(character);
/// ```
fn is_word_character(character: char) -> bool {
    return character.is_ascii_alphanumeric() || character == '_';
}

/// What:
///     Replace every whole-token occurrence of one literal with a placeholder.
/// Why:
///     A commit prefix or machine name replaces only where no token character touches it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceToken({ placeholder, text, token });
/// ```
fn replace_token(
    text: &str,
    token: &str,
    placeholder: &str,
) -> String {
    if token.is_empty() {
        return String::from(text);
    }
    let mut out = String::new();
    // Where the next copied part starts.
    let mut cursor: usize = 0;
    // Where the next search starts.
    let mut search: usize = 0;
    while let Some(offset) = text[search..].find(token) {
        // Start of this candidate occurrence.
        let start = search + offset;
        // End of this candidate occurrence.
        let end = start + token.len();
        // Whether the character before and after the occurrence are token boundaries.
        let before_ok = text[..start]
            .chars()
            .next_back()
            .is_none_or(|character| return !is_token_boundary_character(character));
        let after_ok = text[end..]
            .chars()
            .next()
            .is_none_or(|character| return !is_token_boundary_character(character));
        if before_ok && after_ok {
            out.push_str(&text[cursor..start]);
            out.push_str(placeholder);
            cursor = end;
            search = end;
        } else {
            // Step one character forward so an overlapping match can still be found.
            let step = text[start..]
                .chars()
                .next()
                .map_or(1, |character| return character.len_utf8());
            search = start + step;
        }
    }
    out.push_str(&text[cursor..]);
    return out;
}

/// What:
///     Replace every whole lowercase hexadecimal hash run of 40 to 64 digits.
/// Why:
///     A commit named in a command by its full hash shares no job key with another commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(/(?<![A-Za-z0-9_-])[0-9a-f]{40,64}(?![A-Za-z0-9_-])/gu, '<commit>');
/// ```
fn replace_full_hashes(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::new();
    // Where the next copied part starts.
    let mut cursor: usize = 0;
    // Where the next search starts.
    let mut search: usize = 0;
    while search < bytes.len() {
        let before_ok = text[..search]
            .chars()
            .next_back()
            .is_none_or(|character| return !is_token_boundary_character(character));
        let byte = bytes[search];
        let is_hex = byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        if before_ok && is_hex {
            // Length of the lowercase hexadecimal run starting here.
            let mut run_end = search;
            while run_end < bytes.len() {
                let run_byte = bytes[run_end];
                if run_byte.is_ascii_digit() || (b'a'..=b'f').contains(&run_byte) {
                    run_end += 1;
                } else {
                    break;
                }
            }
            let run_length = run_end - search;
            let after_ok = text[run_end..]
                .chars()
                .next()
                .is_none_or(|character| return !is_token_boundary_character(character));
            if (FULL_COMMIT_HASH_MIN_LENGTH..=FULL_COMMIT_HASH_MAX_LENGTH).contains(&run_length)
                && after_ok
            {
                out.push_str(&text[cursor..search]);
                out.push_str(COMMIT_PLACEHOLDER);
                cursor = run_end;
                search = run_end;
                continue;
            }
            search = run_end;
            continue;
        }
        // Step one character forward.
        let step = text[search..]
            .chars()
            .next()
            .map_or(1, |character| return character.len_utf8());
        search += step;
    }
    out.push_str(&text[cursor..]);
    return out;
}

/// What:
///     Replace generated machine names such as `wt-deadbeef` and `mvm-wt-deadbeef`.
/// Why:
///     The TypeScript replaces the shape its generated machine names always have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(/\b(?:mvm-)?(?:ephemeral|wt)-[0-9a-f]{8}\b/gu, '<machine>');
/// ```
fn replace_generated_machine_names(text: &str) -> String {
    let mut out = String::new();
    // Where the next copied part starts.
    let mut cursor: usize = 0;
    // Where the next search starts.
    let mut search: usize = 0;
    while search < text.len() {
        let remainder = &text[search..];
        let before_ok = text[..search]
            .chars()
            .next_back()
            .is_none_or(|character| return !is_word_character(character));
        // Length of the matched prefix up to the hyphen, when the word shape matches.
        let prefix_length: Option<usize> = if let Some(rest) = remainder.strip_prefix("mvm-") {
            if rest.starts_with("ephemeral") {
                Some(4 + "ephemeral".len())
            } else if rest.starts_with("wt") {
                Some(4 + 2)
            } else {
                None
            }
        } else if remainder.starts_with("ephemeral") {
            Some("ephemeral".len())
        } else if remainder.starts_with("wt") {
            Some(2)
        } else {
            None
        };
        if let Some(prefix) = prefix_length {
            if remainder.as_bytes().get(prefix) == Some(&b'-') {
                // Index just after the hyphen.
                let digits_start = prefix + 1;
                // The eight lowercase hexadecimal digits after the hyphen.
                let digits = remainder.get(digits_start..digits_start + 8);
                let digits_ok = digits.is_some_and(|digits_text| {
                    return digits_text.len() == 8
                        && digits_text.bytes().all(|byte| {
                            return byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
                        });
                });
                let after_ok = remainder.get(digits_start + 8..).is_some_and(|after| {
                    return after
                        .chars()
                        .next()
                        .is_none_or(|character| return !is_word_character(character));
                });
                if digits_ok && after_ok && before_ok {
                    let end = search + digits_start + 8;
                    out.push_str(&text[cursor..search]);
                    out.push_str(MACHINE_PLACEHOLDER);
                    cursor = end;
                    search = end;
                    continue;
                }
            }
        }
        // Step one character forward.
        let step = remainder
            .chars()
            .next()
            .map_or(1, |character| return character.len_utf8());
        search += step;
    }
    out.push_str(&text[cursor..]);
    return out;
}

/// What:
///     Remove commit hashes and temporary machine names from a command line.
/// Why:
///     Runs of the same command must share one record file whatever commits and machines they used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalisedCommand({ commit, temporaryNames, words });
/// ```
pub fn normalised_command(
    words: &[&str],
    commit: Option<&str>,
    temporary_names: &[&str],
) -> String {
    // Command words joined with single spaces before normalization.
    let mut text = words.join(" ");
    if let Some(commit_text) = commit {
        // Commit spellings the command may carry: the full hash and its short prefixes.
        let commit_length = commit_text.chars().count();
        if commit_length >= SHORT_COMMIT_PREFIX_LENGTH {
            let mut prefixes: Vec<String> = vec![String::from(commit_text)];
            let last = commit_length.min(LONG_COMMIT_PREFIX_LENGTH);
            for length in SHORT_COMMIT_PREFIX_LENGTH..=last {
                // The commit's first `length` characters.
                let prefix: String = commit_text.chars().take(length).collect();
                if !prefixes.contains(&prefix) {
                    prefixes.push(prefix);
                }
            }
            for prefix in prefixes.iter() {
                text = replace_token(&text, prefix.as_str(), COMMIT_PLACEHOLDER);
            }
        }
    }
    text = replace_full_hashes(&text);
    for name in temporary_names {
        text = replace_token(&text, name, MACHINE_PLACEHOLDER);
        // The name with mvm's prefix, which Beam names its machine with.
        let prefixed = format!("mvm-{name}");
        text = replace_token(&text, prefixed.as_str(), MACHINE_PLACEHOLDER);
    }
    text = replace_generated_machine_names(&text);
    return text;
}
