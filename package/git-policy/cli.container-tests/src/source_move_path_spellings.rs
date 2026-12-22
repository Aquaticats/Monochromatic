//! What:
//!  Every spelling of a folder's name a file can write,
//!  and the module chains a `crate::` path names a folder by.
//! Why:
//!  A file that writes one carried folder as a path and as an unrewritten
//!  spelling is refused before anything is written.
//!  Captured from `native-source-folder-move-the-spellings-a-file-writes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { spellingsOfAFolderIn, crateChainsOf } from './native-source-folder-move-the-spellings-a-file-writes.ts';
//! ```

/// Import the shared linear boundary scanner.
use crate::source_move_path_lexing::{
    BeforeRule,
    is_js_whitespace,
    replace_matches,
};
/// Import the folder module path helper.
use crate::source_move_path_paths::module_path_of_folder;
/// Import the file suffixes a move reads.
use crate::source_move_path_types::THE_FILE_SUFFIXES_A_MOVE_READS;

// Count every non-overlapping whole spelling match under the named rules.
fn count_spelling(
    text: &str,
    spelling: &str,
    before: BeforeRule,
    after: crate::source_move_path_lexing::AfterRule,
) -> usize {
    let replaced: String = replace_matches(text, spelling, "\u{0}", before, after, false);
    return replaced.matches('\u{0}').count();
}

// Count the `crate::<chain>::` spellings not followed by one of the child folders.
fn count_crate_chain(
    text: &str,
    chain: &str,
    child_folders: &[String],
) -> usize {
    let needle: String = format!("crate::{chain}::");
    let mut count: usize = 0;
    let mut at: usize = 0;
    while at + needle.len() <= text.len() {
        if !text[at..].starts_with(&needle) {
            at += 1;
            continue;
        }
        let after: usize = at + needle.len();
        let blocked: bool = child_folders.iter().any(|child| {
            return text[after..].starts_with(&format!("{child}::"));
        });
        if !blocked {
            count += 1;
        }
        at = after;
    }
    return count;
}

/// How many runs of quoted path segments write one folder's own name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// quotedPathRunsIn({ text, name, sourceRoot });
/// ```
fn quoted_path_runs_in(
    text: &str,
    name: &str,
    source_root: &str,
) -> usize {
    let bytes: &[u8] = text.as_bytes();
    let mut runs: usize = 0;
    let mut at: usize = 0;
    while at < bytes.len() {
        let matched: Option<(Vec<String>, usize)> = quoted_run_at(text, at);
        let (segments, end) = match matched {
            Some(value) => value,
            None => {
                at += 1;
                continue;
            }
        };
        at = end;
        if segments.len() < 2 {
            continue;
        }
        let spells: bool = segments.iter().enumerate().any(|(position, segment)| {
            if segment != name {
                return false;
            }
            let root: Option<&String> = position
                .checked_sub(1)
                .and_then(|index| return segments.get(index));
            if root.is_some_and(|value| return is_a_root_of_a_path(value, source_root)) {
                return true;
            }
            let after: &[String] = &segments[position + 1..];
            if after.is_empty() || !after.iter().all(|one| return is_a_plain_path_name(one)) {
                return false;
            }
            return after.last().is_some_and(|last| return is_a_file_name(last));
        });
        if spells {
            runs += 1;
        }
    }
    return runs;
}

// Read one quoted segment at a byte offset, with its end after the closing quote.
fn quoted_segment_at(
    text: &str,
    at: usize,
) -> Option<(String, usize)> {
    let bytes: &[u8] = text.as_bytes();
    let quote: u8 = *bytes.get(at)?;
    if quote != b'\'' && quote != b'"' {
        return None;
    }
    let mut cursor: usize = at + 1;
    while cursor < bytes.len() {
        let byte: u8 = bytes[cursor];
        if byte == b'\'' || byte == b'"' {
            if byte != quote {
                return None;
            }
            return Some((text[at + 1..cursor].to_string(), cursor + 1));
        }
        cursor += 1;
    }
    return None;
}

// Read one run of two or more quoted segments written beside each other.
fn quoted_run_at(
    text: &str,
    at: usize,
) -> Option<(Vec<String>, usize)> {
    let (first, mut cursor) = match quoted_segment_at(text, at) {
        Some(segment) if is_quote_byte(text.as_bytes().get(at)) => segment,
        _ => return None,
    };
    let mut segments: Vec<String> = Vec::new();
    segments.push(first);
    loop {
        let after_space: usize = after_spaces(text, cursor);
        if text.as_bytes().get(after_space) != Some(&b',') {
            break;
        }
        let after_comma: usize = after_spaces(text, after_space + 1);
        match quoted_segment_at(text, after_comma) {
            Some((segment, next)) => {
                segments.push(segment);
                cursor = next;
            }
            None => break,
        }
    }
    return Some((segments, cursor));
}

// Whether one byte slot holds a single or double quote.
fn is_quote_byte(byte: Option<&u8>) -> bool {
    return byte.is_some_and(|value| return *value == b'\'' || *value == b'"');
}

// Advance past JavaScript whitespace starting at one byte offset.
fn after_spaces(
    text: &str,
    at: usize,
) -> usize {
    let mut cursor: usize = at;
    for character in text[at..].chars() {
        if !is_js_whitespace(character) {
            break;
        }
        cursor += character.len_utf8();
    }
    return cursor;
}

// Whether one quoted segment is a root a crate path climbs in from.
fn is_a_root_of_a_path(
    segment: &str,
    source_root: &str,
) -> bool {
    if segment == "src" {
        return true;
    }
    if !source_root.is_empty() && segment == source_root {
        return true;
    }
    return segment == "." || segment == "..";
}

// Whether one quoted segment is a plain name of a path.
fn is_a_plain_path_name(segment: &str) -> bool {
    if segment == "." || segment == ".." {
        return true;
    }
    let mut characters = segment.chars();
    let first: Option<char> = characters.next();
    if first.is_none_or(|character| return character == '-' || character == '.') {
        return false;
    }
    for character in segment.chars() {
        let allowed: bool = character == '-'
            || character == '_'
            || character == '.'
            || character.is_ascii_digit()
            || character.is_ascii_uppercase()
            || character.is_ascii_lowercase();
        if !allowed {
            return false;
        }
    }
    return true;
}

// Whether one quoted segment names a file the move reads.
fn is_a_file_name(segment: &str) -> bool {
    return THE_FILE_SUFFIXES_A_MOVE_READS
        .iter()
        .any(|suffix| return segment.ends_with(suffix));
}

/// Every spelling of a folder's name a file writes,
/// with how many times it writes each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spellingsOfAFolderIn({ text, name, crateChains, sourceRoot, childFolders });
/// ```
pub fn spellings_of_a_folder_in(
    text: &str,
    name: &str,
    crate_chains: &[String],
    source_root: &str,
    child_folders: &[String],
) -> Vec<(String, usize)> {
    let mut found: Vec<(String, usize)> = Vec::new();
    let slash_spelling: String = format!("{name}/");
    let path_count: usize = count_spelling(
        text,
        &slash_spelling,
        BeforeRule::FolderSpelling,
        crate::source_move_path_lexing::AfterRule::WholeRewrite,
    );
    if path_count > 0 {
        found.push((slash_spelling, path_count));
    }
    for chain in crate_chains {
        let spelling: String = format!("crate::{chain}::");
        let count: usize = count_crate_chain(text, chain, child_folders);
        if count > 0 {
            match found
                .iter_mut()
                .find(|(key, _value)| return key == &spelling)
            {
                Some((_key, held)) => *held += count,
                None => found.push((spelling, count)),
            }
        }
    }
    let runs: usize = quoted_path_runs_in(text, name, source_root);
    let run_spelling: String = format!("a run's '{name}'");
    if runs > 0 {
        match found
            .iter_mut()
            .find(|(key, _value)| return key == &run_spelling)
        {
            Some((_key, held)) => *held += runs,
            None => found.push((run_spelling, runs)),
        }
    }
    return found;
}

/// The module chains a `crate::` path spells one folder by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crateChainsOf({ path, sourceRoot });
/// ```
pub fn crate_chains_of(
    path: &str,
    source_root: &str,
) -> Vec<String> {
    let under_the_root: String = module_path_of_folder(path, source_root)
        .split('/')
        .collect::<Vec<&str>>()
        .join("::");
    let carrying_the_root: String = path.split('/').collect::<Vec<&str>>().join("::");
    if carrying_the_root == under_the_root {
        return vec![under_the_root];
    }
    return vec![under_the_root, carrying_the_root];
}
