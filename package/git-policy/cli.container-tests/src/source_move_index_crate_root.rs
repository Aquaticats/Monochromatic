//! What:
//!  The crate root's declarations,
//!  the shelf or target declaration replacing a moved folder,
//!  and manifest source-root path rewrites.
//! Why:
//!  A folder that moves under a shelf changes what the crate root declares,
//!  and a level take rewrites manifest paths that name the source root.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-crate-root-and-its-reexports.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { crateRootDeclaring, crateRootText, manifestText } from './native-source-folder-move-the-crate-root-and-its-reexports.ts';
//! ```

/// Import the shared placement and group records.
use crate::source_move_index_top_docs_of_a_shelf::{
    doc_lines_of,
    level_sentence,
};
/// What:
///  `DOC_LINE_TEXT_LIMIT` is the number of characters one doc-comment line may carry before it wraps.
///  Its sibling `sound` line lengths of the rest of the source are not measured.
/// Why:
///  the generated level sentences are wrapped to that width before they are written into the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOC_LINE_TEXT_LIMIT = 80;
/// ```
use crate::source_move_index_types::DOC_LINE_TEXT_LIMIT;
/// What:
///  `FilePlacement` is one placed file's source,
///  target folder,
///  module and shelf as the placement rule answered it.
///  Its sibling `PlacementAnswer` holds every placement of one read.
/// Why:
///  `crate_root_declaring` reads each placement's shelf and target folder to declare the level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placement: FilePlacement = answer.placements[0];
/// ```
use crate::source_placement::FilePlacement;
/// What:
///  `TheGroupOfEachTargetFolder` is the recorded group of every target folder a move writes to.
///  Its sibling `FilePlacement` carries one file's shelf rather than each folder's group.
/// Why:
///  the crate root's doc sentence for a level is chosen from its group record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const group: TheGroupOfEachTargetFolder = { ... };
/// ```
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// What:
///  `BTreeSet` is a sorted set of owned strings,
///  holding the level names already declared.
///  Its sibling `HashSet` would give the names no stable order.
/// Why:
///  a level that two placements name is declared once in the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const declared = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The crate root's own text with a level this move creates declared.
pub fn crate_root_declaring(
    text: &str,
    placements: &[FilePlacement],
    group: &TheGroupOfEachTargetFolder,
) -> String {
    // The crate root's own lines.
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    // Each declaration this move appends.
    let mut declarations: Vec<String> = Vec::new();
    // The level names already handled.
    let mut declared: BTreeSet<String> = BTreeSet::new();
    for placement in placements {
        // The name the crate root declares for this placement.
        let name: String = match &placement.shelf {
            Some(shelf) => shelf.clone(),
            None => {
                if placement.target_folder.is_empty() {
                    placement.target_module.clone()
                } else {
                    placement.target_folder.clone()
                }
            }
        };
        if name.is_empty() || declared.contains(&name) {
            continue;
        }
        declared.insert(name.clone());
        let declaration: String = format!("pub mod {name};");
        if lines.iter().any(|line| return line.trim() == declaration) {
            continue;
        }
        let sentence: String = level_sentence(placement, &name, group);
        for part in doc_lines_of(&sentence, DOC_LINE_TEXT_LIMIT) {
            declarations.push(format!("/// {part}"));
        }
        declarations.push(declaration);
    }
    if declarations.is_empty() {
        return text.to_string();
    }
    lines.extend(declarations);
    return lines.join("\n");
}

/// Whether one trimmed line declares the old folder,
/// whatever visibility stands in front of `mod`.
fn is_old_folder_declaration(
    line: &str,
    old_folder: &str,
) -> bool {
    let wanted: String = format!("mod {old_folder};");
    if line == wanted {
        return true;
    }
    let after_pub: &str = match line.strip_prefix("pub") {
        Some(found) => found,
        None => return false,
    };
    let after_visibility: &str = if after_pub.starts_with('(') {
        match after_pub.find(')') {
            Some(close) => &after_pub[close + 1..],
            None => return false,
        }
    } else {
        after_pub
    };
    let mut characters = after_visibility.chars();
    match characters.next() {
        Some(character) if character.is_whitespace() => {}
        _ => return false,
    }
    let rest: &str = after_visibility.trim_start_matches(|character: char| {
        return character.is_whitespace();
    });
    return rest == wanted;
}

/// The first line of the doc comment and attributes that stand above a declaration.
fn doc_start_of(
    lines: &[String],
    at: usize,
) -> usize {
    // The first line the declaration owns.
    let mut start: usize = at;
    while start > 0 {
        let above: &str = lines[start - 1].trim_start();
        if !above.starts_with("///") && !above.starts_with("#[") {
            break;
        }
        start -= 1;
    }
    return start;
}

/// The crate root's own text with the moved folder's declaration given to its shelf.
pub fn crate_root_text(
    text: &str,
    old_folder: &str,
    placements: &[FilePlacement],
    group: &TheGroupOfEachTargetFolder,
) -> String {
    let lines: Vec<String> = text.split('\n').map(String::from).collect();
    // The line the old declaration stands on.
    let mut at: Option<usize> = None;
    for (position, line) in lines.iter().enumerate() {
        if is_old_folder_declaration(line.trim(), old_folder) {
            at = Some(position);
            break;
        }
    }
    let declaration_at: usize = match at {
        Some(found) => found,
        None => return text.to_string(),
    };
    let start: usize = doc_start_of(&lines, declaration_at);
    // The attributes the old declaration carried.
    let mut carried: Vec<String> = Vec::new();
    for line in &lines[start..declaration_at] {
        if line.trim_start().starts_with("#[") {
            carried.push(line.clone());
        }
    }
    // The declarations written in the old one's place.
    let mut declarations: Vec<String> = Vec::new();
    let mut declared: BTreeSet<String> = BTreeSet::new();
    for placement in placements {
        let name: String = match &placement.shelf {
            Some(shelf) => shelf.clone(),
            None => placement.target_folder.clone(),
        };
        if declared.contains(&name) {
            continue;
        }
        declared.insert(name.clone());
        let declaration: String = format!("pub mod {name};");
        if lines.iter().any(|line| return line.trim() == declaration) {
            continue;
        }
        let sentence: String = level_sentence(placement, &name, group);
        for part in doc_lines_of(&sentence, DOC_LINE_TEXT_LIMIT) {
            declarations.push(format!("/// {part}"));
        }
        declarations.extend(carried.iter().cloned());
        declarations.push(declaration);
    }
    let mut rebuilt: Vec<String> = Vec::new();
    rebuilt.extend(lines[..start].iter().cloned());
    rebuilt.extend(declarations);
    rebuilt.extend(lines[declaration_at + 1..].iter().cloned());
    return rebuilt.join("\n");
}

/// A manifest's text with `src/<source root>/` paths rewritten to `src/`.
pub fn manifest_text(
    text: &str,
    source_root: &str,
) -> String {
    let wanted: String = format!("src/{source_root}/");
    return text.replace(&wanted, "src/");
}
