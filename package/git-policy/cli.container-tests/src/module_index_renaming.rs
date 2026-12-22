//! What:
//!  One carried line with the one name it must take after the move:
//!  a `mod` declaration,
//!  a `#[path]` value,
//!  a `use` item,
//!  a list entry and a top-doc fence.
//! Why:
//!  Every rename replaces only the one name the placement changes,
//!  leaving every other character as it stood so no sentence or attribute is lost.
//!  Captured from `package/git-policy/cli/bin/native-one-index-per-target-folder-renaming-a-carried-line.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { declarationRenamed, pathRenamed, useRenamed, entryRenamed, fenceFor } from './native-one-index-per-target-folder-renaming-a-carried-line.ts';
//! ```

/// Import the visibility and space scanners used by `mod` renaming.
use crate::module_index_line_text::{
    skip_spaces,
    visibility_end,
};
/// Import UTF-16 position helpers that match JavaScript slicing.
use crate::module_index_text_units::{
    index_of_units,
    js_slice,
    starts_with_at,
    utf16_len,
};

/// The keyword a `mod` line declares with.
const MOD_KEYWORD: &str = "mod";
/// The keyword a `use` item re-exports with.
const USE_KEYWORD: &str = "use";
/// The two characters a `#[path]` attribute opens with.
const PATH_ATTRIBUTE: &str = "#[path";
/// The one character a `#[path]` value stands in.
const QUOTE: char = '"';
/// The extension every Rust file's name ends with.
const RUST_EXTENSION: &str = ".rs";
/// The separator between a folder's name and its index file's name in a top doc's fence.
const INDEX_PATH_TAIL: &str = "/index.ts";
/// The position no character stands at,
/// which every scan that found nothing answers.
const NOT_FOUND: isize = -1;

/// The position of one `mod` declaration's module name in its line,
/// or -1 when the line does not hold it where a declaration would.
fn name_position(
    declaration: &str,
    name: &str,
) -> isize {
    let text: &str = declaration.trim();
    let first_text: &str = declaration.trim_start();
    let leading: usize = utf16_len(declaration) - utf16_len(first_text);
    let after_visibility: usize = visibility_end(text, 0);
    let keyword_at: isize = index_of_units(text, MOD_KEYWORD, after_visibility);
    if keyword_at == NOT_FOUND {
        return NOT_FOUND;
    }
    let keyword_end: isize =
        keyword_at + isize::try_from(MOD_KEYWORD.len()).expect("mod keyword length fits in isize");
    let keyword_end_unit: usize =
        usize::try_from(keyword_end).expect("keyword offset plus three is non-negative");
    let at: usize = skip_spaces(text, keyword_end_unit);
    if !starts_with_at(text, name, at) {
        return NOT_FOUND;
    }
    return isize::try_from(leading).expect("leading spaces fit in isize")
        + isize::try_from(at).expect("name position fits in isize");
}

/// One `mod` declaration with its module renamed.
pub fn declaration_renamed(
    declaration: &str,
    name: &str,
    target_module: &str,
) -> String {
    let at: isize = name_position(declaration, name);
    if at == NOT_FOUND {
        return String::from(declaration);
    }
    let head: String = js_slice(declaration, 0, at);
    let tail_start: isize =
        at + isize::try_from(utf16_len(name)).expect("module name length fits in isize");
    let tail: String = js_slice(declaration, tail_start, isize::MAX);
    return format!("{head}{target_module}{tail}");
}

/// One line with a `#[path]` value rewritten to the file the renamed module declares.
pub fn path_renamed(
    line: &str,
    target_module: &str,
) -> String {
    let attribute_at: usize = match line.find(PATH_ATTRIBUTE) {
        Some(found) => found,
        None => return String::from(line),
    };
    let opening_relative: usize = match line[attribute_at..].find(QUOTE) {
        Some(found) => found,
        None => return String::from(line),
    };
    let opening: usize = attribute_at + opening_relative;
    let closing_relative: usize = match line[opening + 1..].find(QUOTE) {
        Some(found) => found,
        None => return String::from(line),
    };
    let closing: usize = opening + 1 + closing_relative;
    let head: &str = &line[..opening + 1];
    let tail: &str = &line[closing..];
    return format!("{head}{target_module}{RUST_EXTENSION}{tail}");
}

/// One `use` item's lines with the module it names first renamed.
pub fn use_renamed(
    lines: &[String],
    module: &str,
    target_module: &str,
) -> Vec<String> {
    let text: String = lines.join("\n");
    let keyword_at: isize = index_of_units(&text, USE_KEYWORD, 0);
    if keyword_at == NOT_FOUND {
        return lines.to_vec();
    }
    let keyword_end: isize =
        keyword_at + isize::try_from(USE_KEYWORD.len()).expect("use keyword length fits in isize");
    let keyword_end_unit: usize =
        usize::try_from(keyword_end).expect("keyword offset plus three is non-negative");
    let at: usize = skip_spaces(&text, keyword_end_unit);
    if !starts_with_at(&text, module, at) {
        return lines.to_vec();
    }
    let at_isize: isize = isize::try_from(at).expect("module position fits in isize");
    let head: String = js_slice(&text, 0, at_isize);
    let tail_start: isize =
        at_isize + isize::try_from(utf16_len(module)).expect("module length fits in isize");
    let tail: String = js_slice(&text, tail_start, isize::MAX);
    let renamed: String = format!("{head}{target_module}{tail}");
    return renamed.split('\n').map(String::from).collect();
}

/// One list entry's line with the file it names renamed to the file the target folder holds.
pub fn entry_renamed(
    line: &str,
    file: &str,
    target_module: &str,
) -> String {
    let old: String = format!("`{file}`");
    let new: String = format!("`{target_module}{RUST_EXTENSION}`");
    return line.replacen(&old, &new, 1);
}

/// The fence paragraph with the old folder's name rewritten to one target folder's.
pub fn fence_for(
    fence: &[String],
    old_folder_name: &str,
    target_folder: &str,
) -> Vec<String> {
    let old: String = format!("{old_folder_name}{INDEX_PATH_TAIL}");
    let new: String = format!("{target_folder}{INDEX_PATH_TAIL}");
    let mut renamed: Vec<String> = Vec::new();
    for line in fence {
        renamed.push(line.replace(&old, &new));
    }
    return renamed;
}
