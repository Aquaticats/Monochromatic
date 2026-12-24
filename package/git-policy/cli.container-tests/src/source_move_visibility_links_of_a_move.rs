//! What:
//!  The folders each target folder's files use,
//!  and whether a folder names another through `crate::`.
//! Why:
//!  The link planner picks a link target from the rewritten text,
//!  reading both a root folder and a shelf folder path.
//!  Captured from `foldersUsed` and `usesFolder` in `native-source-folder-move-the-links-of-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { foldersUsed, usesFolder } from './native-source-folder-move-the-links-of-a-move.ts';
//! ```

/// Import sorted maps and sets for deterministic folder answers.
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of folder names or paths.
///  Its sibling `HashSet` would give those names no stable order.
/// Why:
///  the link reader keeps each folder once while it matches the moved folder's links.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folders = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// Import the ASCII word-boundary rule for `crate::` paths.
use crate::source_move_visibility_rust_scanner::word_boundary_before;
/// Import the placement input record.
use crate::source_move_visibility_types::VisibilityPlacement;

/// Whether a byte may continue a `crate::` path segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSegmentByte(code: number): boolean { return code === 95 || /[a-z0-9]/.test(String.fromCharCode(code)); }
/// ```
fn is_segment_byte(byte: u8) -> bool {
    if byte == b'_' {
        return true;
    }
    if byte.is_ascii_lowercase() {
        return true;
    }
    return byte.is_ascii_digit();
}

/// The end of one lowercase path segment at a place,
/// or None when no segment begins there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function segmentEnd(text: string, at: number): number | undefined
/// ```
fn segment_end(
    text: &str,
    at: usize,
) -> Option<usize> {
    // The text's bytes,
    // whose ASCII segment rules the scanner reads.
    let bytes: &[u8] = text.as_bytes();
    // The segment's first byte.
    let first: u8 = bytes.get(at).copied()?;
    if first != b'_' && !first.is_ascii_lowercase() {
        return None;
    }
    // Where the segment being read stands.
    let mut cursor: usize = at + 1;
    while cursor < bytes.len() && is_segment_byte(bytes[cursor]) {
        cursor += 1;
    }
    return Some(cursor);
}

/// The two-character separator a path segment ends with,
/// which is either `::` or `;`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function separatorEnd(text: string, at: number): number | undefined { return text.startsWith('::', at) ? at + 2 : text.startsWith(';', at) ? at + 1 : undefined; }
/// ```
fn separator_end(
    text: &str,
    at: usize,
) -> Option<usize> {
    if text[at..].starts_with("::") {
        return Some(at + 2);
    }
    if text[at..].starts_with(';') {
        return Some(at + 1);
    }
    return None;
}

/// Each `crate::<first>` path's first segment in one text,
/// with the end of its whole match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateFirstMatches(text: string): { first: string; end: number }[]
/// ```
fn crate_first_matches(text: &str) -> Vec<(String, usize)> {
    // The matches found so far.
    let mut matches: Vec<(String, usize)> = Vec::new();
    // Where the next `crate::` search begins.
    let mut search: usize = 0;
    loop {
        // Where `crate::` occurs next.
        let found: Option<usize> = text[search..].find("crate::");
        let at: usize = match found {
            Some(offset) => search + offset,
            None => break,
        };
        let bytes: &[u8] = text.as_bytes();
        if !word_boundary_before(bytes, at) {
            search = at + 1;
            continue;
        }
        // Where the first segment starts.
        let segment_start: usize = at + "crate::".len();
        // Where the first segment ends.
        let Some(segment_end_at) = segment_end(text, segment_start) else {
            search = at + 1;
            continue;
        };
        // Where the following separator ends.
        let Some(match_end) = separator_end(text, segment_end_at) else {
            search = at + 1;
            continue;
        };
        matches.push((text[segment_start..segment_end_at].to_string(), match_end));
        search = match_end;
    }
    return matches;
}

/// Each `crate::<first>::<second>` path's second segment in one text,
/// with the end of its whole match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function crateSecondMatches(text: string): { second: string; end: number }[]
/// ```
fn crate_second_matches(text: &str) -> Vec<(String, usize)> {
    // The matches found so far.
    let mut matches: Vec<(String, usize)> = Vec::new();
    // Where the next `crate::` search begins.
    let mut search: usize = 0;
    loop {
        // Where `crate::` occurs next.
        let found: Option<usize> = text[search..].find("crate::");
        let at: usize = match found {
            Some(offset) => search + offset,
            None => break,
        };
        let bytes: &[u8] = text.as_bytes();
        if !word_boundary_before(bytes, at) {
            search = at + 1;
            continue;
        }
        // Where the first segment starts.
        let first_start: usize = at + "crate::".len();
        // Where the first segment ends.
        let Some(first_end) = segment_end(text, first_start) else {
            search = at + 1;
            continue;
        };
        if !text[first_end..].starts_with("::") {
            search = at + 1;
            continue;
        }
        // Where the second segment starts.
        let second_start: usize = first_end + 2;
        // Where the second segment ends.
        let Some(second_end) = segment_end(text, second_start) else {
            search = at + 1;
            continue;
        };
        // Where the following separator ends.
        let Some(match_end) = separator_end(text, second_end) else {
            search = at + 1;
            continue;
        };
        matches.push((text[second_start..second_end].to_string(), match_end));
        search = match_end;
    }
    return matches;
}

/// The folders each target folder's files use,
/// read from the rewritten text of the crate's sources.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersUsed({ placements, newSourceText, oldFolder }): Map<string, Set<string>>
/// ```
pub fn folders_used(
    placements: &[VisibilityPlacement],
    new_source_text: &BTreeMap<String, String>,
    old_folder: &str,
) -> BTreeMap<String, BTreeSet<String>> {
    // The folders each target folder uses.
    let mut used: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for placement in placements {
        used.entry(placement.target_folder.clone()).or_default();
    }
    for placement in placements {
        // The file's rewritten text,
        // or empty when the reading holds none.
        let text: &str = match new_source_text.get(&format!("src/{}", placement.source)) {
            Some(found) => found.as_str(),
            None => "",
        };
        for (first, _) in crate_first_matches(text) {
            if first == old_folder || first.is_empty() {
                continue;
            }
            used.entry(placement.target_folder.clone())
                .or_default()
                .insert(first);
        }
        for (second, _) in crate_second_matches(text) {
            used.entry(placement.target_folder.clone())
                .or_default()
                .insert(second);
        }
    }
    return used;
}

/// Whether one text names a target folder after `crate::`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textUsesFolder({ text, prefix }): boolean { return new RegExp(`(?<![A-Za-z0-9_])crate::${escapeForRegExp(prefix)}(?:::|;)`, 'u').test(text); }
/// ```
fn text_uses_folder(
    text: &str,
    prefix: &str,
) -> bool {
    // The literal path the pattern looks for.
    let needle: String = format!("crate::{prefix}");
    // Where the next search begins.
    let mut search: usize = 0;
    loop {
        // Where the literal path occurs next.
        let found: Option<usize> = text[search..].find(&needle);
        let at: usize = match found {
            Some(offset) => search + offset,
            None => return false,
        };
        let bytes: &[u8] = text.as_bytes();
        // Where the folder segment after the prefix ends.
        let after_prefix: usize = at + needle.len();
        if word_boundary_before(bytes, at) {
            let separator_ok: bool =
                text[after_prefix..].starts_with("::") || text[after_prefix..].starts_with(';');
            if separator_ok {
                return true;
            }
        }
        search = at + 1;
    }
}

/// Whether a folder's own files use one target folder,
/// read from the rewritten text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usesFolder({ newSourceText, folder, target, modulePaths }): boolean
/// ```
pub fn uses_folder(
    new_source_text: &BTreeMap<String, String>,
    folder: &str,
    target: &str,
    module_paths: &BTreeMap<String, String>,
) -> bool {
    // The segment the target folder is named by.
    let prefix: &str = match module_paths.get(target) {
        Some(found) => found.as_str(),
        None => target,
    };
    // The folder prefix each file's key must carry.
    let folder_prefix: String = format!("src/{folder}/");
    for (path, text) in new_source_text {
        if !path.starts_with(&folder_prefix) {
            continue;
        }
        if text_uses_folder(text, prefix) {
            return true;
        }
    }
    return false;
}
