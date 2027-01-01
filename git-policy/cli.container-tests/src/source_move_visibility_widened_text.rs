//! What:
//!  A moved file's text with each item a user reaches from another target folder widened to `pub(crate)`.
//! Why:
//!  A user that lands outside a narrow item's module subtree would be refused by the compiler,
//!  so the move widens the item with the user that proved it.
//!  Captured from `native-source-folder-move-a-user-in-another-folder.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { widenedTextOf } from './native-source-folder-move-a-user-in-another-folder.ts';
//! ```

/// Import sorted map and set collections for deterministic users.
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of widened item names.
///  Its sibling `HashSet` would give those names no stable order.
/// Why:
///  the widening collector keeps each proved item once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const widened = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// Import the narrow item scanner.
use crate::source_move_visibility_narrow_items::narrow_items_of;
/// Import the restricted field scanner.
use crate::source_move_visibility_restricted_fields::restricted_fields_of;
/// Import whole-word and visibility replacement scanners.
use crate::source_move_visibility_rust_scanner::contains_whole_word;
/// What:
///  `replace_narrow_visibility` is one line with its first narrow visibility replaced by `pub(crate)`,
///  or none when the line carries none.
///  Its sibling `widened_text_of` applies it to one file's text.
/// Why:
///  a proved item's field gains crate visibility when its folder moves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replaceNarrowVisibility({ line });
/// ```
use crate::source_move_visibility_rust_scanner::replace_narrow_visibility;
/// Import the answer records.
use crate::source_move_visibility_types::WidenedField;
/// What:
///  `WidenedItem` is one item a move widens with the user that proves it.
///  Its sibling `WidenedField` is one field a move widens instead.
/// Why:
///  the widened text records each item it widens so the report can name them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item: WidenedItem = { file, line, item, usedBy, folder };
/// ```
use crate::source_move_visibility_types::WidenedItem;
/// What:
///  `WidenedText` is one file's widened text with each proof and field.
///  Its sibling `widened_text_of` produces that answer.
/// Why:
///  the widening reader keeps the file text beside the items it widened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: WidenedText = { text, widened, widenedFields };
/// ```
use crate::source_move_visibility_types::WidenedText;
/// Import the source line splitter.
use crate::source_placement_text_lines::lines_of;

/// The inputs one moved file's widening reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WidenedTextInput = { text: string; source: string; targetFolder: string; folderOf: Map<string, string>; oldSourceText: Map<string, string>; movedSources?: Set<string> };
/// ```
pub struct WidenedTextInput<'a> {
    /// The file's text as the move would write it.
    pub text: &'a str,
    /// The file's path under the crate's root.
    pub source: &'a str,
    /// The target folder the file lands in.
    pub target_folder: &'a str,
    /// The folder each placed file lands in,
    /// keyed by its path under the crate's root.
    pub folder_of: &'a BTreeMap<String, String>,
    /// Every source file's text before the move,
    /// keyed by its path under the crate's root.
    pub old_source_text: &'a BTreeMap<String, String>,
    /// The sources a move of some files carries away.
    pub moved_sources: Option<&'a BTreeSet<String>>,
}

/// The user that reaches one item from another target folder.
struct UserProof {
    /// The user's path under the crate's root.
    used_by: String,
    /// The folder the user lands in after the move.
    folder: String,
}

/// The directory part of one relative path,
/// as Node's POSIX `dirname` spells it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dirname(path: string): string { const at = path.lastIndexOf('/'); return at === -1 ? '.' : at === 0 ? '/' : path.slice(0, at); }
/// ```
fn node_dirname(path: &str) -> String {
    // Where the last slash stands.
    let slash: Option<usize> = path.rfind('/');
    return match slash {
        None => ".".to_string(),
        Some(0) => "/".to_string(),
        Some(at) => path[..at].to_string(),
    };
}

/// The first file of another target folder that names one item,
/// in path order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function userInAnotherFolderOf(input): { usedBy: string; folder: string } | undefined
/// ```
fn user_in_another_folder_of(
    item: &str,
    declaring: &str,
    folder_of: &BTreeMap<String, String>,
    here: &str,
    old_source_text: &BTreeMap<String, String>,
    moved_sources: Option<&BTreeSet<String>>,
) -> Option<UserProof> {
    // The declaring file without the crate's `src/` prefix.
    let declaring_under_source: &str = declaring.strip_prefix("src/").unwrap_or(declaring);
    // Every source file's text in sorted path order.
    for (path, text) in old_source_text {
        if !path.ends_with(".rs") || path == declaring {
            continue;
        }
        if !contains_whole_word(text, item) {
            continue;
        }
        // The user's path without the crate's `src/` prefix.
        let under_source: &str = path.strip_prefix("src/").unwrap_or(path);
        // The folder the user lands in after the move.
        let mapped_folder: Option<&String> = folder_of.get(path);
        let folder: String = match mapped_folder {
            Some(found) => found.clone(),
            None => {
                // The user's current folder from its path.
                let current: String = node_dirname(under_source);
                if current == "." {
                    String::new()
                } else {
                    current
                }
            }
        };
        if folder == here {
            continue;
        }
        if moved_sources.is_some() {
            // The declaring file's folder before the move.
            let here_before: String = node_dirname(declaring_under_source);
            // The user's folder before the move.
            let user_before: String = node_dirname(under_source);
            if user_before != here_before {
                continue;
            }
        }
        return Some(UserProof {
            used_by: path.clone(),
            folder,
        });
    }
    return None;
}

/// One moved file's text with each proved item and field widened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function widenedTextOf(input: WidenedTextInput): { text: string; widened: Widened[]; fields: WidenedField[] }
/// ```
pub fn widened_text_of(input: WidenedTextInput<'_>) -> WidenedText {
    // The file's text before the rewrite.
    let before: &str = match input.old_source_text.get(input.source) {
        Some(found) => found.as_str(),
        None => input.text,
    };
    // The items this file declares narrowly.
    let narrow: Vec<crate::source_move_visibility_types::NarrowItem> = narrow_items_of(before);
    if narrow.is_empty() {
        return WidenedText {
            text: input.text.to_string(),
            widened: Vec::new(),
            fields: Vec::new(),
        };
    }
    // The lines a widened declaration rewrites.
    let mut lines: Vec<String> = lines_of(input.text);
    // Each item the move widens.
    let mut widened: Vec<WidenedItem> = Vec::new();
    for item in &narrow {
        // The first user that reaches the item from another target folder.
        let user: Option<UserProof> = user_in_another_folder_of(
            &item.item,
            input.source,
            input.folder_of,
            input.target_folder,
            input.old_source_text,
            input.moved_sources,
        );
        let Some(found_user) = user else {
            continue;
        };
        // The zero-based line the declaration stands on.
        let at: usize = item.line.saturating_sub(1);
        let Some(line) = lines.get(at).cloned() else {
            continue;
        };
        // The line with its narrow visibility widened.
        let Some(replaced) = replace_narrow_visibility(&line) else {
            continue;
        };
        if replaced == line {
            continue;
        }
        lines[at] = replaced;
        widened.push(WidenedItem {
            file: input.source.to_string(),
            line: item.line,
            item: item.item.clone(),
            used_by: found_user.used_by,
            folder: found_user.folder,
        });
    }
    // The names of every type the move widened.
    let mut widened_names: BTreeSet<String> = BTreeSet::new();
    for one in &widened {
        widened_names.insert(one.item.clone());
    }
    // Each restricted field of a wide type that this text widens.
    let mut fields: Vec<WidenedField> = Vec::new();
    for field in restricted_fields_of(before) {
        // Whether the field's type is `pub(crate)` or wider.
        let type_is_wide: bool = widened_names.contains(&field.type_name)
            || field.type_visibility == "pub(crate)"
            || field.type_visibility == "pub";
        if !type_is_wide {
            continue;
        }
        // The zero-based line the field stands on.
        let at: usize = field.line.saturating_sub(1);
        let Some(line) = lines.get(at).cloned() else {
            continue;
        };
        // The line with its field visibility widened.
        let Some(replaced) = replace_narrow_visibility(&line) else {
            continue;
        };
        if replaced == line {
            continue;
        }
        lines[at] = replaced;
        fields.push(WidenedField {
            file: input.source.to_string(),
            line: field.line,
            type_name: field.type_name,
        });
    }
    if widened.is_empty() && fields.is_empty() {
        return WidenedText {
            text: input.text.to_string(),
            widened: Vec::new(),
            fields: Vec::new(),
        };
    }
    return WidenedText {
        text: lines.join("\n"),
        widened,
        fields,
    };
}
