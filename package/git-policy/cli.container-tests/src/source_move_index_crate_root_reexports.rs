//! What:
//!  The re-exports a line needs when files leave a folder,
//!  and the relative include and path attributes a level take shortens.
//! Why:
//!  A folder that keeps standing now carries its leaving module's re-exports in the target folder,
//!  and files that move up one level must shorten paths that leave `src/`.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-crate-root-and-its-reexports.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { dropOneParent, reexportsOfTheFilesLeaving } from './native-source-folder-move-the-crate-root-and-its-reexports.ts';
//! ```

/// Import the module index parser and re-export reader.
use crate::module_index_old_index_reading::parse_old_index;
use crate::module_index_parts::OldItem;
use crate::module_index_reexports::reexported_names_of;
/// Import the UTF-16 length helper.
use crate::module_index_text_units::utf16_len;
/// Import the narrow records and file reader.
use crate::source_move_index_files_and_paths::{
    dirname,
    module_path_of,
    read_text_or_missing,
};
use crate::source_move_index_types::{
    LeavingFiles,
    PathRewrite,
    SourceMoveIndexError,
};
use crate::source_placement::FilePlacement;
use std::path::Path;

/// The rewrites a line naming an old index re-export needs when a module leaves the folder.
pub fn reexports_of_the_files_leaving(
    crate_root: &Path,
    old_folder: &str,
    leaving: &LeavingFiles,
    placements: &[FilePlacement],
) -> Result<Vec<PathRewrite>, SourceMoveIndexError> {
    // The old folder's index.
    let index_path: std::path::PathBuf =
        crate_root.join("src").join(&leaving.folder).join("mod.rs");
    let text: Option<String> = read_text_or_missing(&index_path)?;
    let index_text: String = match text {
        Some(found) => found,
        None => return Ok(Vec::new()),
    };
    // Each old name with the path that now carries it.
    let mut reexports: Vec<PathRewrite> = Vec::new();
    let parsed = parse_old_index(&index_text);
    for item in &parsed.items {
        let (item_lines, item_module): (&Vec<String>, &String) = match item {
            OldItem::Mod {
                ..
            } => continue,
            OldItem::Use {
                lines,
                module,
                ..
            } => (lines, module),
        };
        // The item's whole text.
        let whole: String = item_lines.join("\n");
        for leaving_module in &leaving.modules {
            let needle: String = format!("{leaving_module}::");
            if !whole.contains(&needle) {
                continue;
            }
            // The placement of the module the item re-exports of.
            let placement: Option<&FilePlacement> = placements.iter().find(|one| {
                return one.module == *leaving_module && one.source != one.target;
            });
            let found: &FilePlacement = match placement {
                Some(one) => one,
                None => continue,
            };
            for named in reexported_names_of(item_lines, item_module) {
                reexports.push(PathRewrite {
                    from: format!("{old_folder}::{named}"),
                    to: format!("{}::{named}", module_path_of(found)),
                    a_whole_path: None,
                    a_list_of_every_target_folder: None,
                });
            }
        }
    }
    reexports.sort_by(|left, right| {
        return utf16_len(&right.from).cmp(&utf16_len(&left.from));
    });
    return Ok(reexports);
}

/// Skip JavaScript whitespace from one byte position.
fn skip_whitespace(
    text: &str,
    from: usize,
) -> usize {
    // The byte position being read.
    let mut at: usize = from;
    while at < text.len() {
        let character: char = match text[at..].chars().next() {
            Some(found) => found,
            None => break,
        };
        if !character.is_whitespace() {
            break;
        }
        at += character.len_utf8();
    }
    return at;
}

/// The head of an include or path attribute at one position,
/// and its byte length,
/// when one matches there.
fn include_head_at(
    text: &str,
    at: usize,
) -> Option<usize> {
    let rest: &str = &text[at..];
    if rest.starts_with("include_str!") || rest.starts_with("include_bytes!") {
        // The keyword length including its exclamation mark.
        let keyword: usize = if rest.starts_with("include_str!") {
            "include_str!".len()
        } else {
            "include_bytes!".len()
        };
        let after_blanks: usize = skip_whitespace(text, at + keyword);
        if text[after_blanks..].starts_with('(') {
            let after_open: usize = skip_whitespace(text, after_blanks + 1);
            if text[after_open..].starts_with('"') {
                return Some(after_open + 1 - at);
            }
        }
    }
    if rest.starts_with("include!") {
        let after_blanks: usize = skip_whitespace(text, at + "include!".len());
        if text[after_blanks..].starts_with('(') {
            let after_open: usize = skip_whitespace(text, after_blanks + 1);
            if text[after_open..].starts_with('"') {
                return Some(after_open + 1 - at);
            }
        }
    }
    if rest.starts_with("#[path = \"") {
        return Some("#[path = \"".len());
    }
    return None;
}

/// One Rust file's text with every include and `#[path]` reaching outside `src/` shortened by one parent.
pub fn drop_one_parent(
    text: &str,
    path: &str,
) -> String {
    // The count of path segments before the file's own folder.
    let depth: usize = dirname(path).split('/').count();
    // The rebuilt text.
    let mut rebuilt: String = String::new();
    // The byte position the scan stands at.
    let mut at: usize = 0;
    while at < text.len() {
        let head: Option<usize> = include_head_at(text, at);
        if let Some(head_len) = head {
            let ups_start: usize = at + head_len;
            let mut ups_end: usize = ups_start;
            while text[ups_end..].starts_with("../") {
                ups_end += 3;
            }
            if ups_end > ups_start {
                let count: usize = (ups_end - ups_start) / 3;
                rebuilt.push_str(&text[at..ups_start]);
                if count < depth {
                    rebuilt.push_str(&text[ups_start..ups_end]);
                } else {
                    rebuilt.push_str(&text[ups_start + 3..ups_end]);
                }
                at = ups_end;
                continue;
            }
        }
        let character: char = match text[at..].chars().next() {
            Some(found) => found,
            None => break,
        };
        rebuilt.push(character);
        at += character.len_utf8();
    }
    return rebuilt;
}
