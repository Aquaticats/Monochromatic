//! What:
//!  The files of one folder in the order the top-doc rule reads:
//!  each file after the files it uses.
//! Why:
//!  An index's list names every file after every file of the folder it uses,
//!  and the scan matches the TypeScript scan over the raw text.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-an-indexs-file-list.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dependencyOrder } from './native-source-folder-move-an-indexs-file-list.ts';
//! ```

/// Import the target folder file record.
use crate::source_move_index_types::TargetFolderFile;
/// Import the UTF-16 comparator.
use monochromatic_javascript_text::javascript_order as compare_utf16;
/// Import ordered maps for module uses and sets for module names.
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of module names one file's text names.
///  Its sibling `HashSet` would give those names no stable order.
/// Why:
///  a file's named modules are collected once and compared against the folder's list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// Whether one ASCII byte may stand in a scanned Rust name.
fn is_scan_name_byte(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || byte == b'_';
}

/// Whether one ASCII byte may begin a lower-case scanned Rust name.
fn is_scan_name_start(byte: u8) -> bool {
    return byte.is_ascii_lowercase() || byte == b'_';
}

/// The modules one file's raw text names through `super::` and `crate::` paths.
fn named_modules_in(text: &str) -> BTreeSet<String> {
    // The modules found in the text.
    let mut named: BTreeSet<String> = BTreeSet::new();
    let bytes: &[u8] = text.as_bytes();
    // The byte position the scan stands at.
    let mut at: usize = 0;
    while at < bytes.len() {
        let previous_is_word: bool = at > 0 && is_scan_name_byte(bytes[at - 1]);
        if !previous_is_word && bytes[at..].starts_with(b"super::") {
            let after_prefix: usize = at + "super::".len();
            if after_prefix < bytes.len() && is_scan_name_start(bytes[after_prefix]) {
                let mut end: usize = after_prefix + 1;
                while end < bytes.len() && is_scan_name_byte(bytes[end]) {
                    end += 1;
                }
                named.insert(text[after_prefix..end].to_string());
                at = end;
                continue;
            }
        }
        if !previous_is_word && bytes[at..].starts_with(b"crate") {
            let mut cursor: usize = at + "crate".len();
            let mut read_any: bool = false;
            while bytes[cursor..].starts_with(b"::")
                && cursor + 2 < bytes.len()
                && is_scan_name_byte(bytes[cursor + 2])
            {
                let segment_start: usize = cursor + 2;
                let mut segment_end: usize = segment_start + 1;
                while segment_end < bytes.len() && is_scan_name_byte(bytes[segment_end]) {
                    segment_end += 1;
                }
                named.insert(text[segment_start..segment_end].to_string());
                read_any = true;
                cursor = segment_end;
            }
            if read_any {
                at = cursor;
                continue;
            }
        }
        at += 1;
    }
    return named;
}

/// The files of one folder in the order the top-doc rule reads:
/// each file after the files it uses.
pub fn dependency_order(files: &[TargetFolderFile]) -> Vec<String> {
    // The modules each file uses of the folder.
    let mut uses: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for file in files {
        let mut named: BTreeSet<String> = named_modules_in(&file.text);
        named.remove(&file.module);
        uses.insert(file.module.clone(), named);
    }
    // The modules already written.
    let mut written: Vec<String> = Vec::new();
    // The modules still to write,
    // in code unit order.
    let mut left: Vec<String> = files
        .iter()
        .map(|file| return file.module.clone())
        .collect();
    left.sort_by(|left_module, right_module| {
        return compare_utf16(left_module, right_module);
    });
    while left.iter().any(|module| return !written.contains(module)) {
        // The first module whose uses are all written.
        let mut ready: Option<String> = None;
        for module in &left {
            if written.contains(module) {
                continue;
            }
            let used: &BTreeSet<String> = match uses.get(module) {
                Some(found) => found,
                None => {
                    ready = Some(module.clone());
                    break;
                }
            };
            let mut all_written: bool = true;
            for used_module in used {
                if !written.contains(used_module) && uses.contains_key(used_module) {
                    all_written = false;
                    break;
                }
            }
            if all_written {
                ready = Some(module.clone());
                break;
            }
        }
        match ready {
            Some(module) => written.push(module),
            None => {
                for module in &left {
                    if !written.contains(module) {
                        written.push(module.clone());
                    }
                }
                break;
            }
        }
    }
    // The file names in the order their modules were written.
    let mut names: Vec<String> = Vec::new();
    for module in &written {
        for file in files {
            if file.module == *module {
                if !file.name.is_empty() {
                    names.push(file.name.clone());
                }
                break;
            }
        }
    }
    return names;
}
