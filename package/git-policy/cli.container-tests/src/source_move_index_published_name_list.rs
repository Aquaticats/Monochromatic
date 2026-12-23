//! What:
//!  The published-name list and the planning data's single-item rows a move renames in place.
//! Why:
//!  A moved module's published names and item rows must name the module where it stands after the move,
//!  and a level take rewrites the source paths its comments name.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-published-name-list.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { planItemList, rewrittenItemRows } from './native-source-folder-move-the-published-name-list.ts';
//! ```

/// Import the crate-root text helpers.
use crate::source_move_index_crate_root::manifest_text;
/// Import the path helpers and file reader.
use crate::source_move_index_files_and_paths::{
    join_posix,
    module_path_of,
    read_text,
    relative_posix,
    without_level,
};
/// Import the narrow records and refusal type.
use crate::source_move_index_types::{
    ITEM_LIST_FILE_NAME,
    ItemRowsAnswer,
    PlannedItemList,
    SOURCE_GUARD_FOLDER,
    SourceMoveIndexError,
};
/// What:
///  `FilePlacement` is one placed file's source,
///  target folder and module.
///  Its sibling `PlacementAnswer` holds every placement of one read.
/// Why:
///  the published-name list is rewritten for every placement the move makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placement: FilePlacement = answer.placements[0];
/// ```
use crate::source_placement::FilePlacement;
/// What:
///  `BTreeMap` is a sorted map from one name to its text or count.
///  Its sibling `HashMap` would give those entries no stable order.
/// Why:
///  the item list is rewritten by name and its rows are answered in sorted order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rows = new Map<string, string>();
/// ```
use std::collections::BTreeMap;
/// What:
///  `Path` is a borrowed filesystem path.
///  Its sibling `PathBuf` is owned and would outlive the call that built it.
/// Why:
///  the input holds the crate root as a borrowed path for the one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateRoot: string = '...';
/// ```
use std::path::Path;

/// The inputs of the published-name list's rewrite.
pub struct PlanItemListInput<'a> {
    /// The crate's root.
    pub crate_root: &'a Path,
    /// The old folder's name.
    pub old_folder: &'a str,
    /// The files the move places.
    pub placements: &'a [FilePlacement],
    /// The source root the crate's sources stand below.
    pub source_root: &'a str,
    /// The old path of each moved file,
    /// mapped to its new path.
    pub new_path_of: &'a BTreeMap<String, String>,
    /// Whether the move takes the source root's level.
    pub level_take: bool,
    /// The crate path a move of some files publishes its items under,
    /// when the whole folder does not move.
    pub old_module_path: Option<&'a str>,
}

/// One line of the published-name list after its keys were rewritten.
fn rewritten_list_line(
    line: &str,
    old_folder: &str,
    placements: &[FilePlacement],
    old_module_path: Option<&str>,
) -> (String, bool) {
    if let Some(old_path) = old_module_path {
        let mut after: String = line.to_string();
        for placement in placements {
            if placement.source == placement.target {
                continue;
            }
            let needle: String = format!("{old_path}::{}", placement.module);
            after = after.replace(&needle, &module_path_of(placement));
        }
        let renamed: bool = after != line;
        return (after, renamed);
    }
    // The line's first word,
    // which is the module path that publishes the name.
    let first: &str = line.split(' ').next().unwrap_or("");
    let segments: Vec<&str> = first.split("::").collect();
    if segments[0] != old_folder {
        return (line.to_string(), false);
    }
    for at in 1..segments.len() {
        let placement: Option<&FilePlacement> = placements
            .iter()
            .find(|entry| return entry.module == segments[at]);
        let found: &FilePlacement = match placement {
            Some(entry) => entry,
            None => continue,
        };
        // The moved module path with the segments below the module kept.
        let mut parts: Vec<String> = vec![found.module_path.clone(), found.target_module.clone()];
        for segment in &segments[at + 1..] {
            parts.push((*segment).to_string());
        }
        parts.retain(|segment| return !segment.is_empty());
        let moved: String = parts.join("::");
        return (format!("{moved}{}", &line[first.len()..]), true);
    }
    return (line.to_string(), false);
}

/// The published-name list's new text,
/// with each key whose folder the move renamed rewritten in place.
pub fn plan_item_list(
    input: &PlanItemListInput<'_>
) -> Result<PlannedItemList, SourceMoveIndexError> {
    // The crate's root as the path helpers spell it.
    let root_text: String = input.crate_root.to_string_lossy().into_owned();
    let before: String = join_posix(
        &root_text,
        &[
            "src",
            input.source_root,
            SOURCE_GUARD_FOLDER,
            ITEM_LIST_FILE_NAME,
        ],
    );
    let relative_before: String = relative_posix(&root_text, &before);
    // The list's path under the crate's root after the move.
    let relative_path: String = match input.new_path_of.get(&relative_before) {
        Some(found) => found.clone(),
        None => {
            if input.level_take {
                without_level(&relative_before, input.source_root)
            } else {
                relative_before.clone()
            }
        }
    };
    let path: String = join_posix(&root_text, &[&relative_path]);
    let text: String = read_text(Path::new(&before))?;
    // Each rewritten line and whether its key changed.
    let mut rewritten: Vec<(String, bool)> = Vec::new();
    for line in text.split('\n') {
        rewritten.push(rewritten_list_line(
            line,
            input.old_folder,
            input.placements,
            input.old_module_path,
        ));
    }
    let mut next: Vec<String> = Vec::new();
    let mut renamed: usize = 0;
    for (line, changed) in &rewritten {
        next.push(line.clone());
        if *changed {
            renamed += 1;
        }
    }
    let joined: String = next.join("\n");
    let written: String = if input.level_take {
        manifest_text(&joined, input.source_root)
    } else {
        joined
    };
    return Ok(PlannedItemList {
        path: relative_posix(&root_text, &path),
        text: written,
        lines: next.len() - 1,
        renamed,
    });
}

/// The planning data's own text with each item row renamed for a renamed module.
pub fn rewritten_item_rows(
    data_path: &Path,
    placements: &[FilePlacement],
) -> Result<ItemRowsAnswer, SourceMoveIndexError> {
    let before: String = read_text(data_path)?;
    // The text as each renamed module's rows are rewritten.
    let mut next: String = before.clone();
    for placement in placements {
        if placement.module == placement.target_module {
            continue;
        }
        let needle: String = format!("\"{}::", placement.module);
        let replacement: String = format!("\"{}::", placement.target_module);
        next = next.replace(&needle, &replacement);
    }
    if next == before {
        return Ok(ItemRowsAnswer::NoRowNamedARenamedModule);
    }
    return Ok(ItemRowsAnswer::Text(next));
}
