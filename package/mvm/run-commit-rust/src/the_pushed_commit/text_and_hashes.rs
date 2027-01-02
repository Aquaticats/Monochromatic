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

/// Whether one text is a full Git commit hash:
/// 40 or 64 lowercase hexadecimal characters.
pub fn is_full_commit_hash_of(text: &str) -> bool {
    return matches!(text.len(), 40 | 64)
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'));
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
    for (byte_index, character) in text.char_indices() {
        if used >= units {
            return &text[..byte_index];
        }
        used += character.len_utf16();
    }
    return text;
}

/// The end of one text,
/// cut before roughly `units` UTF-16 code units,
/// never inside a character.
fn end_of(
    text: &str,
    units: usize,
) -> &str {
    let mut used: usize = 0;
    for (byte_index, character) in text.char_indices().rev() {
        if used >= units {
            return &text[byte_index + character.len_utf8()..];
        }
        used += character.len_utf16();
    }
    return text;
}

/// One command output as a message quotes it:
/// whole when short,
/// else its two quoted ends with the byte count left out.
pub(super) fn excerpt_of_command_output(text: &str) -> String {
    if utf16_length_of(text) <= QUOTED_END_CHARACTERS + QUOTED_END_CHARACTERS {
        return text.to_owned();
    }
    let beginning: &str = beginning_of(text, QUOTED_END_CHARACTERS);
    let end: &str = end_of(text, QUOTED_END_CHARACTERS);
    let quoted_bytes: usize = beginning.len() + end.len();
    return format!(
        "{beginning}\n[... {} of {} bytes left out ...]\n{end}",
        text.len() - quoted_bytes,
        text.len()
    );
}
