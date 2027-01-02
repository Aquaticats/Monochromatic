//! Text cuts and the full-hash test,
//! and the quoting of a long command output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit-remote.ts isFullCommitHashOf, commit-git-query.ts gitFailureWordsOf
//! // words, command-output-excerpt.ts excerptOfCommandOutput
//! ```

/// Characters quoted from each end of a long output,
/// as today's program quotes them.
const QUOTED_END_CHARACTERS: usize = 1_000;

/// Whether one character is whitespace for a JavaScript `trim`.
fn is_js_whitespace(character: char) -> bool {
    // Rust's whitespace table is JavaScript's trimming set except
    // U+0085, which Rust counts and JavaScript does not,
    // and U+FEFF, which JavaScript counts and Rust does not.
    return (character.is_whitespace() && character != '\u{0085}') || character == '\u{FEFF}';
}

/// One text without its leading and trailing JavaScript whitespace.
pub(super) fn js_trim(text: &str) -> &str {
    return text.trim_matches(is_js_whitespace);
}

/// Whether one text is a full Git commit hash:
/// 40 or 64 lowercase hexadecimal characters.
pub fn is_full_commit_hash_of(text: &str) -> bool {
    return matches!(text.len(), 40 | 64)
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
}

/// The first space- or tab-separated word of one line.
pub(super) fn first_word_of(line: &str) -> &str {
    return match line.find([' ', '\t']) {
        Some(at) => &line[..at],
        None => line,
    };
}

/// One text with every leading slash removed.
pub(super) fn without_leading_slashes_of(text: &str) -> &str {
    return text.trim_start_matches('/');
}

/// The length of one text in UTF-16 code units,
/// the length a JavaScript string reports.
fn utf16_length_of(text: &str) -> usize {
    return text.encode_utf16().count();
}

/// The beginning of one text,
/// cut after roughly `units` UTF-16 code units,
/// never inside a character.
fn beginning_of(
    text: &str,
    units: usize,
) -> &str {
    let mut used: usize = 0;
    let mut end_byte: usize = text.len();
    for (byte_index, character) in text.char_indices() {
        if used >= units {
            end_byte = byte_index;
            break;
        }
        used += character.len_utf16();
    }
    return &text[..end_byte];
}

/// The end of one text,
/// cut before roughly `units` UTF-16 code units,
/// never inside a character.
fn end_of(
    text: &str,
    units: usize,
) -> &str {
    let mut used: usize = 0;
    let mut start_byte: usize = 0;
    for (byte_index, character) in text.char_indices().rev() {
        if used >= units {
            start_byte = byte_index + character.len_utf8();
            break;
        }
        used += character.len_utf16();
    }
    return &text[start_byte..];
}

/// One command output as a message quotes it:
/// whole when short,
/// else its two quoted ends with the byte count left out.
pub(super) fn excerpt_of_command_output(text: &str) -> String {
    if utf16_length_of(text) > QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS {
        let beginning: &str = beginning_of(text, QUOTED_END_CHARACTERS);
        let end: &str = end_of(text, QUOTED_END_CHARACTERS);
        let quoted_bytes: usize = beginning.len() + end.len();
        let total_bytes: usize = text.len();
        return format!(
            "{beginning}\n[... {} of {total_bytes} bytes left out ...]\n{end}",
            total_bytes - quoted_bytes
        );
    }
    return text.to_owned();
}
