//! What:
//!  Production-text reading,
//!  folder-name matching and link/entry walking for the allow-list port.
//! Why:
//!  Layout proofs read only production code,
//!  folder uses match a module path's own module or a module file directly in the folder,
//!  and link discovery walks entries without following links.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { productionTextOf, everyEntryUnder, isALink } from './native-source-folder-move-the-files-a-move-rewrites.ts';
//! ```

/// Import filesystem reading for entries and links.
use std::fs;
/// Import paths for folder walking.
use std::path::Path;
/// Import the ordered map for folder paths.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import path and sorting helpers.
use crate::source_move_allow_paths::module_path_of_folder;
/// What:
///  `sort_code_units` sorts strings by their code units,
///  as JavaScript's `toSorted` does.
///  Its sibling Rust's default sort compares bytes and would order some non-ASCII names differently.
/// Why:
///  the proof lists and allow-list lines are compared as sorted JavaScript arrays in fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// values.toSorted();
/// ```
use crate::source_move_allow_paths::sort_code_units;

/// Whether one path is a file only tests compile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isATestFile({ path }) { const parts = path.split('/'); const name = parts.at(-1) ?? ''; if (name.endsWith('_tests.rs') || name.endsWith('_test.rs') || name === 'tests.rs') return true; return parts.slice(0, -1).includes('tests'); }
/// ```
pub fn is_a_test_file(path: &str) -> bool {
    let segments: Vec<&str> = path.split('/').collect();
    let name: &str = match segments.last() {
        Some(found) => found,
        None => "",
    };
    if name.ends_with("_tests.rs") || name.ends_with("_test.rs") || name == "tests.rs" {
        return true;
    }
    return segments[..segments.len().saturating_sub(1)].contains(&"tests");
}

/// The text of one file as the layout rules read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function productionTextOf({ text, path }) { if (isATestFile({ path })) return ''; const kept = []; const lines = text.split('\n'); let at = 0; while (at < lines.length) { const line = lines[at].trim(); if (!line.startsWith('#[cfg(test)]')) { kept.push(lines[at]); at += 1; continue; } at += 1; while (at < lines.length && lines[at].trim().startsWith('#[') && !lines[at].includes('{') && !lines[at].includes(';')) at += 1; if (at >= lines.length) break; at += 1; let open = 0; let scanned = at - 1; while (scanned < lines.length) { for (const ch of lines[scanned]) { if (ch === '{') open += 1; if (ch === '}') open -= 1; } if (open <= 0) break; scanned += 1; } at = Math.max(at, scanned + 1); } return kept.join('\n'); }
/// ```
pub fn production_text_of(
    text: &str,
    path: &str,
) -> String {
    if is_a_test_file(path) {
        return String::new();
    }
    let mut kept: Vec<&str> = Vec::new();
    let lines: Vec<&str> = text.split('\n').collect();
    let mut at: usize = 0;
    while at < lines.len() {
        let line: &str = lines[at].trim();
        if !line.starts_with("#[cfg(test)]") {
            kept.push(lines[at]);
            at += 1;
            continue;
        }
        at += 1;
        while at < lines.len()
            && lines[at].trim().starts_with("#[")
            && !lines[at].contains('{')
            && !lines[at].contains(';')
        {
            at += 1;
        }
        if at >= lines.len() {
            break;
        }
        at += 1;
        let mut open: isize = 0;
        let mut scanned: usize = at - 1;
        while scanned < lines.len() {
            for character in lines[scanned].chars() {
                if character == '{' {
                    open += 1;
                }
                if character == '}' {
                    open -= 1;
                }
            }
            if open <= 0 {
                break;
            }
            scanned += 1;
        }
        let next: usize = scanned + 1;
        at = if at > next { at } else { next };
    }
    return kept.join("\n");
}

/// Whether one path is a symbolic link,
/// read without following it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function isALink({ path }) { try { await readlink(path); return true; } catch { return false; } }
/// ```
pub fn is_a_link(path: &Path) -> bool {
    return fs::read_link(path).is_ok();
}

/// Every entry below one folder,
/// files and folders alike,
/// in code-unit order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function everyEntryUnder({ folder, below = '' }) { const entries = await readdir(folder, { withFileTypes: true }); const results = []; for (const entry of entries) { const path = below === '' ? entry.name : `${below}/${entry.name}`; if (!entry.isDirectory()) results.push(path); else results.push(...await everyEntryUnder({ folder: join(folder, entry.name), below: path })); } return results.toSorted(); }
/// ```
pub fn every_entry_under(
    folder: &Path,
    below: &str,
) -> Result<Vec<String>, std::io::Error> {
    let entries = fs::read_dir(folder)?;
    let mut results: Vec<String> = Vec::new();
    for entry_result in entries {
        let entry = entry_result?;
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let path: String = if below.is_empty() {
            name
        } else {
            format!("{below}/{name}")
        };
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            let mut deeper: Vec<String> =
                every_entry_under(&entry.path(), path.as_str())?;
            results.append(&mut deeper);
        } else {
            results.push(path);
        }
    }
    sort_code_units(&mut results);
    return Ok(results);
}

/// Whether one text names a folder through its module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.matchAll(new RegExp(`crate::invocation(?![A-Za-z0-9_:])`, 'gu'));
/// ```
pub fn text_names_folder(
    text: &str,
    folder: &str,
    source_root: &str,
    source_paths: &[String],
    folder_paths: &OrderedStringMap<String>,
) -> bool {
    if folder.is_empty() {
        return false;
    }
    let module_path: String = module_path_of_folder(folder, source_root);
    let prefix: String = format!("crate::{}", module_path.replace('/', "::"));
    let mut from_search: usize = 0;
    while let Some(offset) = text[from_search..].find(&prefix) {
        let at: usize = from_search + offset;
        let rest: &str = &text[at + prefix.len()..];
        let next: Option<u8> = rest.as_bytes().first().copied();
        let direct_ok: bool = match next {
            Some(byte) => {
                !(byte.is_ascii_alphanumeric()
                    || byte == b'_'
                    || byte == b':')
            }
            None => true,
        };
        if direct_ok {
            return true;
        }
        from_search = at + 1;
    }
    let separator: String = format!("{prefix}::");
    let bytes: &[u8] = text.as_bytes();
    let mut from_second: usize = 0;
    while let Some(offset) = text[from_second..].find(&separator) {
        let at: usize = from_second + offset;
        let name_start: usize = at + separator.len();
        if let Some(byte) = bytes.get(name_start)
            && (byte.is_ascii_alphabetic() || *byte == b'_')
        {
            let mut name_end: usize = name_start + 1;
            while name_end < bytes.len() && is_name_byte(bytes[name_end]) {
                name_end += 1;
            }
            let name: String = text[name_start..name_end].to_string();
            if !is_folder_inside(folder, &name, source_paths, folder_paths) {
                return true;
            }
        }
        from_second = at + 1;
    }
    return false;
}

/// Whether a byte may stand inside a Rust name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[A-Za-z0-9_]/.test(character);
/// ```
pub fn is_name_byte(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || byte == b'_';
}

/// Whether one folder holds a child folder of one name,
/// now or after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFolderInside({ folder, name, sourcePaths, folderPaths }) { if (sourcePaths.some((path) => path.startsWith(`src/${folder}/${name}/`))) return true; return [...folderPaths.values()].some((path) => path === `${folder}/${name}`); }
/// ```
fn is_folder_inside(
    folder: &str,
    name: &str,
    source_paths: &[String],
    folder_paths: &OrderedStringMap<String>,
) -> bool {
    let below: String = format!("src/{folder}/{name}/");
    if source_paths.iter().any(|path| return path.starts_with(&below)) {
        return true;
    }
    let after_the_move: String = format!("{folder}/{name}");
    return folder_paths
        .values()
        .any(|path| return path == &after_the_move);
}
