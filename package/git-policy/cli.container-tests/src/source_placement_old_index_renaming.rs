//! What:
//!  Renaming the one name a carried line changes:
//!  module,
//!  path value,
//!  use module,
//!  list file and fence.
//! Why:
//!  Every rename replaces only the name the placement changes,
//!  leaving every other character as the old index wrote it.
//!  A line whose name cannot be found comes back unchanged.
//!  Captured from `native-one-index-per-target-folder-renaming-a-carried-line.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { declarationRenamed, entryRenamed, fenceFor, pathRenamed, useRenamed } from './native-one-index-per-target-folder-renaming-a-carried-line.ts';
//! ```

/// Import the visibility and spacing readers.
use crate::source_placement_old_index_lines::{
    skip_spaces,
    visibility_end,
};

/// The keyword a `mod` line declares with.
const MOD_KEYWORD: &str = "mod";
/// The keyword a `use` item re-exports with.
const USE_KEYWORD: &str = "use";
/// The attribute marker a path value stands in.
const PATH_ATTRIBUTE_MARKER: &str = "#[path";
/// The extension every Rust file name ends with.
const RUST_EXTENSION: &str = ".rs";
/// The tail that names a TypeScript index in a top-doc fence.
const INDEX_PATH_TAIL: &str = "/index.ts";

/// The position of one `mod` declaration's module name in its line.
fn name_position(
    declaration: &str,
    name: &str,
) -> Option<usize> {
    // The declaration's own text without outer spaces.
    let text: &str = declaration.trim();
    // How many characters stand before the text.
    let leading: usize = declaration.len() - declaration.trim_start().len();
    // The position after the declaration's visibility.
    let after_visibility: usize = visibility_end(text, 0);
    // The position of the keyword that declares the module.
    let keyword_offset: usize = text[after_visibility..].find(MOD_KEYWORD)?;
    let keyword_at: usize = after_visibility + keyword_offset;
    // The position the module name starts at.
    let at: usize = skip_spaces(text, keyword_at + MOD_KEYWORD.len());
    if !text[at..].starts_with(name) {
        return None;
    }
    return Some(leading + at);
}

/// One `mod` declaration with its module renamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declarationRenamed({ declaration, name, targetModule }: { declaration: string; name: string; targetModule: string }): string
/// ```
pub fn declaration_renamed(
    declaration: &str,
    name: &str,
    target_module: &str,
) -> String {
    // The position the module name starts at.
    let at: usize = match name_position(declaration, name) {
        Some(found) => found,
        None => return declaration.to_string(),
    };
    // Everything before and after the module name.
    let head: &str = &declaration[..at];
    let tail: &str = &declaration[at + name.len()..];
    return format!("{head}{target_module}{tail}");
}

/// One line with a `#[path]` value rewritten to the renamed module's file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathRenamed({ line, targetModule }: { line: string; targetModule: string }): string
/// ```
pub fn path_renamed(
    line: &str,
    target_module: &str,
) -> String {
    // The position the attribute starts at.
    let attribute_found: Option<usize> = line.find(PATH_ATTRIBUTE_MARKER);
    let attribute_at: usize = match attribute_found {
        Some(found) => found,
        None => return line.to_string(),
    };
    // The position of the quote opening the value.
    let opening_found: Option<usize> = line[attribute_at..].find('"');
    let opening: usize = match opening_found {
        Some(offset) => attribute_at + offset,
        None => return line.to_string(),
    };
    // The position of the quote closing it.
    let closing: Option<usize> = line[opening + 1..].find('"');
    match closing {
        Some(offset) => {
            let close: usize = opening + 1 + offset;
            let head: &str = &line[..opening + 1];
            let tail: &str = &line[close..];
            return format!("{head}{target_module}{RUST_EXTENSION}{tail}");
        }
        None => return line.to_string(),
    }
}

/// One `use` item's lines with the module it names first renamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function useRenamed({ lines, module, targetModule }: { lines: string[]; module: string; targetModule: string }): string[]
/// ```
pub fn use_renamed(
    lines: &[String],
    module: &str,
    target_module: &str,
) -> Vec<String> {
    // The item's whole text over all its lines.
    let text: String = lines.join("\n");
    // The position of the keyword the item re-exports with.
    let keyword_found: Option<usize> = text.find(USE_KEYWORD);
    let keyword_at: usize = match keyword_found {
        Some(found) => found,
        None => return lines.to_vec(),
    };
    // The position the module name starts at.
    let at: usize = skip_spaces(&text, keyword_at + USE_KEYWORD.len());
    if !text[at..].starts_with(module) {
        return lines.to_vec();
    }
    // The item's text with its first module replaced.
    let head: &str = &text[..at];
    let renamed: String = format!("{head}{target_module}{}", &text[at + module.len()..]);
    return renamed.split('\n').map(str::to_string).collect();
}

/// One list entry's line with the file it names renamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryRenamed({ line, file, targetModule }: { line: string; file: string; targetModule: string }): string
/// ```
pub fn entry_renamed(
    line: &str,
    file: &str,
    target_module: &str,
) -> String {
    let old_name: String = format!("`{file}`");
    let new_name: String = format!("`{target_module}{RUST_EXTENSION}`");
    return line.replacen(&old_name, &new_name, 1);
}

/// The fence lines with the old folder's name rewritten to one target folder's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fenceFor({ fence, oldFolderName, targetFolder }: { fence: string[]; oldFolderName: string; targetFolder: string }): string[]
/// ```
pub fn fence_for(
    fence: &[String],
    old_folder_name: &str,
    target_folder: &str,
) -> Vec<String> {
    let old_tail: String = format!("{old_folder_name}{INDEX_PATH_TAIL}");
    let new_tail: String = format!("{target_folder}{INDEX_PATH_TAIL}");
    // Each fence line with the folder name replaced.
    let mut renamed: Vec<String> = Vec::new();
    for line in fence {
        renamed.push(line.replace(&old_tail, &new_tail));
    }
    return renamed;
}
