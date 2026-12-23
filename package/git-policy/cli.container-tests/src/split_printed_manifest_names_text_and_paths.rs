//! What:
//!  The line and path helpers the split printed manifest names readers share.
//! Why:
//!  The published list,
//!  the byte-test reading and the printed line all fold text
//!  and name a file relative to a root the same way.
//!  The line splitter and the Node path calculation come from the existing helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { entryLines, firstFew, nameInTree, oneLine } from './the-crate-split-rounds-left-lines.ts';
//! ```

/// Import the existing Node relative path calculation.
use crate::source_layout_node_paths::relative_posix;
/// Import the shared line splitter.
use crate::source_placement_text_lines::lines_of;
/// Import path types for the root and the named file.
use std::path::Path;

/// What:
///  The entry lines of one record file:
///  trimmed,
///  without blank lines and without lines beginning with `#`.
/// Why:
///  The published-name list and every allow list of this package are written that way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryLines({ text }: { text: string }): readonly string[]
/// ```
pub fn entry_lines(text: &str) -> Vec<String> {
    // The entry lines found so far.
    let mut entries: Vec<String> = Vec::new();
    for line in lines_of(text) {
        // The line without whitespace at either end.
        let trimmed: String = line.trim().to_string();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        entries.push(trimmed);
    }
    return entries;
}

/// Whether one character is whitespace the one-line fold joins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHITESPACE = new Set([' ', '\t', '\n', '\r', '\f', '\v']);
/// ```
fn is_fold_whitespace(character: char) -> bool {
    return matches!(
        character,
        ' ' | '\t' | '\n' | '\r' | '\u{000c}' | '\u{000b}'
    );
}

/// What:
///  One text as a single line with every run of whitespace folded into one space.
/// Why:
///  Another program's message may span lines and the reading prints one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneLine({ text }: { text: string }): string
/// ```
pub fn one_line(text: &str) -> String {
    // The words found so far.
    let mut words: Vec<String> = Vec::new();
    // Where the word being read began, or None between words.
    let mut open: Option<usize> = None;
    for (index, character) in text.char_indices() {
        if !is_fold_whitespace(character) {
            if open.is_none() {
                open = Some(index);
            }
            continue;
        }
        if let Some(start) = open {
            words.push(text[start..index].to_string());
            open = None;
        }
    }
    if let Some(start) = open {
        words.push(text[start..].to_string());
    }
    return words.join(" ");
}

/// What:
///  One path as a line names it:
///  relative to the root,
///  with forward slashes.
/// Why:
///  Every refusal and every entry names a file from the repository's top level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameInTree({ root, path }: { root: string; path: string }): string
/// ```
pub fn name_in_tree(
    root: &Path,
    path: &Path,
) -> String {
    // The root and path as forward-slash text for the Node calculation.
    let root_text: String = root.to_string_lossy().into_owned();
    let path_text: String = path.to_string_lossy().into_owned();
    return relative_posix(root_text.as_str(), path_text.as_str());
}

/// What:
///  Up to three names of a list,
///  with an ellipsis when the list holds more.
/// Why:
///  The printed line gives examples of the counting files rather than every one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstFew(names: readonly string[]): string
/// ```
pub fn first_few(names: &[String]) -> String {
    /// How many names a line prints before it stops naming them.
    const NAMED: usize = 3;
    if names.len() <= NAMED {
        return names.join(", ");
    }
    return format!("{}, ...", names[..NAMED].join(", "));
}
