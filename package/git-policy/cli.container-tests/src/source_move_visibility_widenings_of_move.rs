//! What:
//!  Every item and field a move widens,
//!  read from the tree and counted for the dry run.
//! Why:
//!  The dry run prints the same widenings a real move writes,
//!  and the counts name test-only files separately.
//!  Captured from `native-source-folder-move-the-widenings-of-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { wideningOfTheMove, wideningsOf } from './native-source-folder-move-the-widenings-of-a-move.ts';
//! ```

/// Import sorted maps and sets for placement keys and moved sources.
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of moved folder names or names already widened.
///  Its sibling `HashSet` would give those names no stable order.
/// Why:
///  the widening reader keeps each moved folder and widened name once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const widened = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// Import path types for the crate root.
use std::path::Path;
/// What:
///  `PathBuf` is an owned growable filesystem path.
///  Its sibling `Path` is borrowed and would not outlive the tree walk that built it.
/// Why:
///  the widening reader keeps the crate root and each moved folder as owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const root = resolve(crateRoot);
/// ```
use std::path::PathBuf;

/// Import the answer and summary records.
use crate::source_move_visibility_types::VisibilityPlacement;
/// What:
///  `WidenedField` is one field a move widens with its type.
///  Its sibling `WidenedItem` is one widened item rather than one field.
/// Why:
///  the widening answer lists each widened field the move causes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const field: WidenedField = { file, line, type };
/// ```
use crate::source_move_visibility_types::WidenedField;
/// What:
///  `WidenedItem` is one item a move widens with the user that proves it.
///  Its sibling `WidenedField` is one widened field rather than one widened item.
/// Why:
///  the widening answer lists each widened item the move causes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item: WidenedItem = { file, line, item, usedBy, folder };
/// ```
use crate::source_move_visibility_types::WidenedItem;
/// What:
///  `WideningOfMoveAnswer` is every widening with the summary a dry run prints.
///  Its sibling `WideningsAnswer` is every widening read from a crate tree and explicit maps.
/// Why:
///  the planner reports the widenings and their summary together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: WideningOfMoveAnswer = { widened, widenedFields, widening };
/// ```
use crate::source_move_visibility_types::WideningOfMoveAnswer;
/// What:
///  `WideningSummary` is the counted summary a dry run prints beside a move:
///  widened lines,
///  widened lines outside tests and widened fields.
///  Its sibling `WideningOfMoveAnswer` is each widening rather than the counts.
/// Why:
///  the planner reduces the widening answer to the three totals a report prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const summary: WideningSummary = { lines, outsideTests, fields };
/// ```
use crate::source_move_visibility_types::WideningSummary;
/// What:
///  `WideningsAnswer` is every widening read from a crate tree and explicit maps.
///  Its sibling `WideningOfMoveAnswer` is what one move's answer prints and reports.
/// Why:
///  the widening reader answers the whole tree's widenings in this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: WideningsAnswer = { widened, widenedFields };
/// ```
use crate::source_move_visibility_types::WideningsAnswer;
/// Import the widened-text reader.
use crate::source_move_visibility_widened_text::WidenedTextInput;
/// What:
///  `widened_text_of` is one moved file's text with each proved item and field widened.
///  Its sibling `widening_of_the_move` reads the whole crate tree for every widening.
/// Why:
///  the widening reader widens each moved file's text with that one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = widenedTextOf({ ... });
/// ```
use crate::source_move_visibility_widened_text::widened_text_of;
/// Import the shared source-tree walk.
use crate::source_placement_reading_the_source_tree::source_tree_files;

/// Every Rust source file's text under one crate's `src/`,
/// keyed by its path under the crate's root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sourceTextsOf({ crateRoot }): Promise<Map<string, string>>
/// ```
fn source_texts_of(crate_root: &Path) -> Result<BTreeMap<String, String>, std::io::Error> {
    // The crate's source folder, which the walk enters.
    let source_root: PathBuf = crate_root.join("src");
    // Every regular file below the source folder.
    let paths: Vec<PathBuf> = source_tree_files(&source_root)?;
    // Each source file's text keyed under the crate's root.
    let mut texts: BTreeMap<String, String> = BTreeMap::new();
    for path in paths {
        if !path.to_string_lossy().ends_with(".rs") {
            continue;
        }
        // The file's path relative to the crate's source folder.
        let relative: String =
            crate::source_move_visibility_source_paths::relative_path(&source_root, &path);
        // The file's whole text.
        let text: String = std::fs::read_to_string(&path)?;
        texts.insert(format!("src/{relative}"), text);
    }
    return Ok(texts);
}

/// The counts a dry run prints beside a move's widenings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wideningSummaryOf({ widened, widenedFields }): WideningSummary
/// ```
pub fn widening_summary_of(
    widened: &[WidenedItem],
    widened_fields: &[WidenedField],
) -> WideningSummary {
    // How many widened items stand outside test-only files.
    let mut outside_tests: usize = 0;
    for one in widened {
        // The file's own segments.
        let segments: Vec<&str> = one.file.split('/').collect();
        // The file's own name.
        let name: &str = segments.last().copied().unwrap_or("");
        let test_only: bool = name.ends_with("_tests.rs")
            || name.ends_with("_test.rs")
            || segments.contains(&"tests");
        if !test_only {
            outside_tests += 1;
        }
    }
    return WideningSummary {
        lines: widened.len(),
        outside_tests,
        fields: widened_fields.len(),
    };
}

/// Every item and field one move widens,
/// read from the crate tree without writing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function wideningsOf({ crateRoot, placements, movedSources }): Promise<WideningsAnswer>
/// ```
pub fn widenings_of(
    crate_root: &Path,
    placements: &[VisibilityPlacement],
    moved_sources: Option<&BTreeSet<String>>,
) -> Result<WideningsAnswer, std::io::Error> {
    // Every Rust source of the crate.
    let sources: BTreeMap<String, String> = source_texts_of(crate_root)?;
    // The target folder of each placed file,
    // keyed by its path under the crate's root.
    let mut folder_of: BTreeMap<String, String> = BTreeMap::new();
    for placement in placements {
        folder_of.insert(
            format!("src/{}", placement.source),
            placement.target_folder.clone(),
        );
    }
    // Each item the move widens.
    let mut widened: Vec<WidenedItem> = Vec::new();
    // Each field the move widens.
    let mut fields: Vec<WidenedField> = Vec::new();
    for placement in placements {
        if !placement.source.ends_with(".rs") {
            continue;
        }
        // The placed file's path under the crate's root.
        let source_key: String = format!("src/{}", placement.source);
        // The file's own text,
        // when the reading holds one.
        let Some(text) = sources.get(&source_key) else {
            continue;
        };
        // What the file's text widens.
        let one = widened_text_of(WidenedTextInput {
            text,
            source: &source_key,
            target_folder: &placement.target_folder,
            folder_of: &folder_of,
            old_source_text: &sources,
            moved_sources,
        });
        widened.extend(one.widened);
        fields.extend(one.fields);
    }
    return Ok(WideningsAnswer {
        widened,
        fields,
    });
}

/// Every item and field one move widens,
/// with the summary the dry run prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function wideningOfTheMove({ crateRoot, placements, movedSources }): Promise<WideningOfMoveAnswer>
/// ```
pub fn widening_of_the_move(
    crate_root: &Path,
    placements: &[VisibilityPlacement],
    moved_sources: Option<&BTreeSet<String>>,
) -> Result<WideningOfMoveAnswer, std::io::Error> {
    // The widenings read from the tree.
    let answer: WideningsAnswer = widenings_of(crate_root, placements, moved_sources)?;
    // The counts the dry run prints.
    let summary: WideningSummary = widening_summary_of(&answer.widened, &answer.fields);
    return Ok(WideningOfMoveAnswer {
        widened: answer.widened,
        widened_fields: answer.fields,
        widening: summary,
    });
}
