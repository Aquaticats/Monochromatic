//! What:
//!  The crate-path scanners the allow-list proof and graph readers share.
//! Why:
//!  The TypeScript family reads `crate::` paths,
//!  folder uses and moved item names with regular expressions,
//!  and the Rust port keeps the same boundaries in linear scans without a regular-expression engine.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { foldersUsed, usesFolder } from './native-source-folder-move-the-links-of-a-move.ts';
//! ```

/// Import the ordered collections for folder-use maps.
use crate::source_move_allow_collections::{
    OrderedStringMap,
    OrderedStringSet,
};
/// Import the placement record for folder use readings.
use crate::source_move_allow_model::AllowFilePlacement;
/// Import the name-byte helper from the source-text reader.
use crate::source_move_allow_source_text::is_name_byte;

/// The first segments of `crate::` paths ending with `::` or `;` in one text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...text.matchAll(/(?<![A-Za-z0-9_])crate::(?<first>[a-z_][a-z0-9_]*)(?:::|;)/gu)].map((m) => m.groups.first);
/// ```
pub fn crate_first_paths(text: &str) -> Vec<String> {
    let bytes: &[u8] = text.as_bytes();
    let mut names: Vec<String> = Vec::new();
    let mut at: usize = 0;
    while at + 7 <= bytes.len() {
        if &text[at..at + 7] != "crate::" {
            at += 1;
            continue;
        }
        let left_ok: bool = at == 0
            || !(bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_');
        if !left_ok {
            at += 1;
            continue;
        }
        let first_start: usize = at + 7;
        if !starts_lower_or_underscore(bytes, first_start) {
            at += 1;
            continue;
        }
        let mut first_end: usize = first_start + 1;
        while first_end < bytes.len() && is_name_byte(bytes[first_end]) {
            first_end += 1;
        }
        let rest: &str = &text[first_end..];
        if rest.starts_with("::") {
            names.push(text[first_start..first_end].to_string());
            at = first_end + 2;
            continue;
        }
        if rest.starts_with(';') {
            names.push(text[first_start..first_end].to_string());
            at = first_end + 1;
            continue;
        }
        at += 1;
    }
    return names;
}

/// The second segments of `crate::` paths under two segments,
/// ending with `::` or `;`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...text.matchAll(/(?<![A-Za-z0-9_])crate::[a-z_][a-z0-9_]*::(?<second>[a-z_][a-z0-9_]*)(?:::|;)/gu)].map((m) => m.groups.second);
/// ```
pub fn crate_second_paths(text: &str) -> Vec<String> {
    let bytes: &[u8] = text.as_bytes();
    let mut names: Vec<String> = Vec::new();
    let mut at: usize = 0;
    while at + 7 <= bytes.len() {
        if &text[at..at + 7] != "crate::" {
            at += 1;
            continue;
        }
        let left_ok: bool = at == 0
            || !(bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_');
        if !left_ok {
            at += 1;
            continue;
        }
        let first_start: usize = at + 7;
        if !starts_lower_or_underscore(bytes, first_start) {
            at += 1;
            continue;
        }
        let mut first_end: usize = first_start + 1;
        while first_end < bytes.len() && is_name_byte(bytes[first_end]) {
            first_end += 1;
        }
        if !text[first_end..].starts_with("::") {
            at += 1;
            continue;
        }
        let second_start: usize = first_end + 2;
        if !starts_lower_or_underscore(bytes, second_start) {
            at += 1;
            continue;
        }
        let mut second_end: usize = second_start + 1;
        while second_end < bytes.len() && is_name_byte(bytes[second_end]) {
            second_end += 1;
        }
        let rest: &str = &text[second_end..];
        if rest.starts_with("::") {
            names.push(text[second_start..second_end].to_string());
            at = second_end + 2;
            continue;
        }
        if rest.starts_with(';') {
            names.push(text[second_start..second_end].to_string());
            at = second_end + 1;
            continue;
        }
        at += 1;
    }
    return names;
}

/// Whether a lowercase name or underscore begins at one byte offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[a-z_]/.test(text[at]);
/// ```
fn starts_lower_or_underscore(
    bytes: &[u8],
    at: usize,
) -> bool {
    match bytes.get(at) {
        Some(byte) => return byte.is_ascii_lowercase() || *byte == b'_',
        None => return false,
    }
}

/// The folders each target folder's moved files use,
/// read from rewritten text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersUsed({ placements, newSourceText, oldFolder }) { const used = new Map(); for (const p of placements) used.set(p.targetFolder, new Set()); for (const p of placements) { const text = newSourceText.get(`src/${p.source}`) ?? ''; for (const found of text.matchAll(/(?<![A-Za-z0-9_])crate::(?<first>[a-z_][a-z0-9_]*)(?:::|;)/gu)) { const first = found.groups.first; if (first === oldFolder) continue; if (first !== '') used.get(p.targetFolder)?.add(first); } for (const found of text.matchAll(/(?<![A-Za-z0-9_])crate::[a-z_][a-z0-9_]*::(?<second>[a-z_][a-z0-9_]*)(?:::|;)/gu)) { const name = found.groups.second; if (name !== undefined) used.get(p.targetFolder)?.add(name); } } return used; }
/// ```
pub fn folders_used(
    placements: &[AllowFilePlacement],
    new_source_text: &OrderedStringMap<String>,
    old_folder: &str,
) -> OrderedStringMap<OrderedStringSet> {
    let mut used: OrderedStringMap<OrderedStringSet> = OrderedStringMap::new();
    for placement in placements {
        used.insert(placement.target_folder.clone(), OrderedStringSet::new());
    }
    for placement in placements {
        let standing: String = format!("src/{}", placement.source);
        let text: String = match new_source_text.get(&standing) {
            Some(found) => found.clone(),
            None => String::new(),
        };
        for first in crate_first_paths(&text) {
            if first == old_folder || first.is_empty() {
                continue;
            }
            if let Some(holder) = used.get_mut(&placement.target_folder) {
                holder.insert(first);
            }
        }
        for second in crate_second_paths(&text) {
            if let Some(holder) = used.get_mut(&placement.target_folder) {
                holder.insert(second);
            }
        }
    }
    return used;
}

/// Whether a folder's own files use one target folder,
/// read from rewritten text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function usesFolder({ newSourceText, folder, target, modulePaths }) { const prefix = modulePaths.get(target) ?? target; for (const [path, text] of newSourceText) { if (!path.startsWith(`src/${folder}/`)) continue; const pattern = new RegExp(`(?<![A-Za-z0-9_])crate::${escapeForRegExp(prefix)}(?:::|;)`, 'u'); if (pattern.test(text)) return true; } return false; }
/// ```
pub fn uses_folder(
    new_source_text: &OrderedStringMap<String>,
    folder: &str,
    target: &str,
    module_paths: &OrderedStringMap<String>,
) -> bool {
    let prefix: String = match module_paths.get(target) {
        Some(found) => found.clone(),
        None => target.to_string(),
    };
    let needle: String = format!("crate::{prefix}");
    let folder_prefix: String = format!("src/{folder}/");
    for (path, text) in new_source_text.iter() {
        if !path.starts_with(&folder_prefix) {
            continue;
        }
        let bytes: &[u8] = text.as_bytes();
        let mut from_search: usize = 0;
        while let Some(offset) = text[from_search..].find(&needle) {
            let at: usize = from_search + offset;
            let left_ok: bool = at == 0
                || !(bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_');
            let rest: &str = &text[at + needle.len()..];
            if left_ok && (rest.starts_with("::") || rest.starts_with(';')) {
                return true;
            }
            from_search = at + 1;
        }
    }
    return false;
}

/// Whether one `crate::` path names a moved item with a full word boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new RegExp(`(?<![A-Za-z0-9_])crate::${escapeForRegExp(name)}(?![A-Za-z0-9_])`, 'u').test(text);
/// ```
pub fn crate_path_mentions_name(
    text: &str,
    name: &str,
) -> bool {
    let needle: String = format!("crate::{name}");
    let bytes: &[u8] = text.as_bytes();
    let mut from_search: usize = 0;
    while let Some(offset) = text[from_search..].find(&needle) {
        let at: usize = from_search + offset;
        let left_ok: bool = at == 0
            || !(bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_');
        let after: usize = at + needle.len();
        let right_ok: bool = match bytes.get(after) {
            Some(byte) => {
                !(byte.is_ascii_alphanumeric() || *byte == b'_')
            }
            None => true,
        };
        if left_ok && right_ok {
            return true;
        }
        from_search = at + 1;
    }
    return false;
}

/// The lowercase crate path chains in one production text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...text.matchAll(/(?<![A-Za-z0-9_])crate::(?<chain>[a-z_][a-z0-9_]*(?:::[a-z_][a-z0-9_]*)*)/gu)].map((m) => m.groups.chain.split('::'));
/// ```
pub fn crate_chains_in(text: &str) -> Vec<Vec<String>> {
    let bytes: &[u8] = text.as_bytes();
    let mut chains: Vec<Vec<String>> = Vec::new();
    let mut at: usize = 0;
    while at + 7 <= bytes.len() {
        if &text[at..at + 7] != "crate::" {
            at += 1;
            continue;
        }
        let left_ok: bool = at == 0
            || !(bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_');
        if !left_ok {
            at += 1;
            continue;
        }
        let first_start: usize = at + 7;
        if !starts_lower_or_underscore(bytes, first_start) {
            at += 1;
            continue;
        }
        let mut cursor: usize = first_start + 1;
        while cursor < bytes.len() && is_name_byte(bytes[cursor]) {
            cursor += 1;
        }
        let mut chain: Vec<String> =
            vec![text[first_start..cursor].to_string()];
        loop {
            if !text[cursor..].starts_with("::") {
                break;
            }
            let next_start: usize = cursor + 2;
            if !starts_lower_or_underscore(bytes, next_start) {
                break;
            }
            let mut next_end: usize = next_start + 1;
            while next_end < bytes.len() && is_name_byte(bytes[next_end]) {
                next_end += 1;
            }
            chain.push(text[next_start..next_end].to_string());
            cursor = next_end;
        }
        chains.push(chain);
        at = cursor;
    }
    return chains;
}
