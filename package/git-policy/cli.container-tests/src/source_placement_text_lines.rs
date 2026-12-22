//! What:
//!  Small line and name scanners the placement readers share.
//! Why:
//!  The Rust port keeps its readings free of regular expressions,
//!  and both the manifest and index readers walk text by lines and Rust name characters.
//!  The TypeScript helpers live in `the-crate-split-rounds-left-lines.ts`,
//!  which is outside this group's public files and is not ported here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { linesOf, wordsOf } from './the-crate-split-rounds-left-lines.ts';
//! ```

/// Whether one byte may stand in a Rust name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isNameCharacter(character: string): boolean
/// ```
pub fn is_name_character(character: u8) -> bool {
    if character == b'_' {
        return true;
    }
    if character.is_ascii_lowercase() {
        return true;
    }
    if character.is_ascii_uppercase() {
        return true;
    }
    return character.is_ascii_digit();
}

/// The names one line spells,
/// split where a byte is not a name character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsOf(line: string): string[] { return line.split(/[^A-Za-z0-9_]+/).filter(Boolean); }
/// ```
pub fn words_of(line: &str) -> Vec<String> {
    // The names found so far, in order.
    let mut words: Vec<String> = Vec::new();
    // Where the name being read began, or None between names.
    let mut open: Option<usize> = None;
    let bytes: &[u8] = line.as_bytes();
    let mut index: usize = 0;
    while index < bytes.len() {
        // Whether this byte may stand in a Rust name.
        let in_name: bool = is_name_character(bytes[index]);
        if in_name {
            if open.is_none() {
                open = Some(index);
            }
            index += 1;
            continue;
        }
        if let Some(start) = open {
            words.push(line[start..index].to_string());
            open = None;
        }
        index += 1;
    }
    if let Some(start) = open {
        words.push(line[start..].to_string());
    }
    return words;
}

/// The lines of one text with the line ending kept off each,
/// as `split('\n')` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesOf(text: string): string[] { return text.split('\n'); }
/// ```
pub fn lines_of(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for part in text.split('\n') {
        lines.push(part.to_string());
    }
    return lines;
}

/// The lines of one text without a trailing empty line left by a final newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linesWithoutTrailingEmpty(text: string): string[] {
///   const lines = text.split('\n');
///   return lines.at(-1) === '' ? lines.slice(0, -1) : lines;
/// }
/// ```
pub fn lines_without_trailing_empty(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = lines_of(text);
    if lines.last().map(|line| return line.as_str()) == Some("") {
        lines.pop();
    }
    return lines;
}
