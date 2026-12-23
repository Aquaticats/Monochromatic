//! What:
//!  The second read of the allow list's lines against the folders the move leaves.
//! Why:
//!  A split makes uses between target folders visible,
//!  so every line about a pair with a target folder at either end must be kept,
//!  added or dropped.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { reconcileUseLines, refuseLinesNamingAFolderTheMoveTookAway } from './native-source-folder-move-reconciling-the-allow-list.ts';
//! ```

/// Import the ordered collections.
use crate::source_move_allow_collections::{
    OrderedStringMap,
    OrderedStringSet,
};
/// Import the graph loop walk.
use crate::source_move_allow_graph::reaches_back;
/// Import the allow-list records.
use crate::source_move_allow_model::{
    AddedAllowLine,
    AllowFilePlacement,
    ReconcileAnswer,
    ReconcileUseLinesInput,
    RefuseLinesInput,
};
/// Import the refusal sentence and shared helpers.
use crate::source_move_allow_proof::an_allow_list_line_the_move_cannot_write;
/// What:
///  `SOURCE_PREFIX` is the `src/` prefix the entries start with,
///  `SourceFolderMoveRefusalError` is the authored refusal this module raises,
///  `last_segment` reads a path's final segment,
///  and `without_level` strips a configured source-root level.
///  Their sibling writing those path strings here would drift from the other allow-list readers.
/// Why:
///  reconciliation names a line's folders with those exact forms and refuses a lost folder with that error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entry = path.startsWith('src/') ? path.slice(4) : path; const last = entry.split('/').at(-1) ?? '';
/// ```
use crate::source_move_allow_text::{
    SOURCE_PREFIX,
    SourceFolderMoveRefusalError,
    last_segment,
    without_level,
};

/// The index of a two-ended line's second folder end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THIRD_WORD = 3;
/// ```
const THIRD_WORD: usize = 3;

/// The fewest words a two-ended line writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WORDS_OF_A_TWO_ENDED_LINE = 3;
/// ```
const WORDS_OF_A_TWO_ENDED_LINE: usize = 3;

/// Refuse every line naming a path under the moved folder that no file stands under after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseLinesNamingAFolderTheMoveTookAway(input) { const carried = new Set([...placements.filter((p) => p.source !== p.target).map((p) => `src/${p.source}`), ...removed]); const standing = [...oldSourceText.keys()].filter((path) => !carried.has(path)).map((path) => levelTake ? withoutLevel({ path, sourceRoot }) : path).concat(placements.map((p) => `src/${p.target}`)); for (const line of lines) { if (line.startsWith('group-file ')) continue; for (const word of line.split(' ')) { if (word !== oldPath && !word.startsWith(`${oldPath}/`)) continue; const segments = word.split('/'); if (segments.includes('uses')) continue; if (segments.at(-1)?.includes('.') === true) continue; if (standing.some((path) => path.startsWith(`${word}/`))) continue; throw new SourceFolderMoveRefusalError(anAllowListLineTheMoveCannotWrite({ line: stoodOn.get(line) ?? line, word })); } } }
/// ```
pub fn refuse_lines_naming_a_folder_the_move_took_away(
    input: &RefuseLinesInput,
) -> Result<(), SourceFolderMoveRefusalError> {
    let mut carried: OrderedStringSet = OrderedStringSet::new();
    for placement in &input.placements {
        if placement.source != placement.target {
            carried.insert(format!("src/{}", placement.source));
        }
    }
    for removed in &input.removed {
        carried.insert(removed.clone());
    }
    let mut standing: Vec<String> = Vec::new();
    for path in input.old_source_text.keys() {
        if carried.contains(path) {
            continue;
        }
        if input.level_take {
            standing.push(without_level(path, &input.source_root));
        } else {
            standing.push(path.clone());
        }
    }
    for placement in &input.placements {
        standing.push(format!("src/{}", placement.target));
    }
    let old_prefix: String = format!("{}/", input.old_path);
    for line in &input.lines {
        if line.starts_with("group-file ") {
            continue;
        }
        for word in line.split(' ') {
            if word != input.old_path && !word.starts_with(&old_prefix) {
                continue;
            }
            let segments: Vec<&str> = word.split('/').collect();
            if segments.contains(&"uses") {
                continue;
            }
            if let Some(last) = segments.last()
                && last.contains('.')
            {
                continue;
            }
            let child_prefix: String = format!("{word}/");
            if standing
                .iter()
                .any(|path| return path.starts_with(&child_prefix))
            {
                continue;
            }
            let original: String = match input.stood_on.get(line) {
                Some(found) => found.clone(),
                None => line.clone(),
            };
            return Err(SourceFolderMoveRefusalError::new(
                an_allow_list_line_the_move_cannot_write(&original, word),
            ));
        }
    }
    return Ok(());
}

/// One list's `uses` and `missing-link` lines,
/// read against the folder graph the move leaves.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconcileUseLines(input) { ... }
/// ```
pub fn reconcile_use_lines(input: &ReconcileUseLinesInput) -> ReconcileAnswer {
    let mut kept: Vec<String> = Vec::new();
    let mut dropped: Vec<String> = Vec::new();
    let mut added: Vec<AddedAllowLine> = Vec::new();
    let mut holds: OrderedStringSet = OrderedStringSet::new();
    for line in &input.lines {
        let words: Vec<&str> = line.split(' ').collect();
        let first: &str = match words.first() {
            Some(found) => *found,
            None => "",
        };
        let two_ended: bool = (first == "uses" || first == "missing-link")
            && words.len() > WORDS_OF_A_TWO_ENDED_LINE
            && words.get(2).copied() == Some("->");
        if !two_ended {
            kept.push(line.clone());
            continue;
        }
        let from: String = match words.get(1) {
            Some(found) => (*found).to_string(),
            None => String::new(),
        };
        let to: String = match words.get(THIRD_WORD) {
            Some(found) => (*found).to_string(),
            None => String::new(),
        };
        if from == to {
            dropped.push(line.clone());
            continue;
        }
        let involved: bool =
            input.target_paths.contains(&from) || input.target_paths.contains(&to);
        if !involved {
            kept.push(line.clone());
            holds.insert(line.clone());
            continue;
        }
        let used: bool = match input.graph.edges.get(&from) {
            Some(targets) => targets.contains(&to),
            None => false,
        };
        let looped: bool = used && reaches_back(&input.graph.edges, &from, &to);
        let has_link: bool = linked(&input.link_paths, &from, &to);
        if first == "uses" {
            if !looped {
                dropped.push(line.clone());
                continue;
            }
            kept.push(line.clone());
            holds.insert(line.clone());
            continue;
        }
        if !used || has_link {
            dropped.push(line.clone());
            continue;
        }
        kept.push(line.clone());
        holds.insert(line.clone());
    }
    let mut pairs: Vec<(String, String)> = Vec::new();
    for (from, targets) in input.graph.edges.iter() {
        for to in targets.iter() {
            pairs.push((from.clone(), to.clone()));
        }
    }
    for (from, to) in pairs {
        if from == to {
            continue;
        }
        if !input.target_paths.contains(&from) && !input.target_paths.contains(&to) {
            continue;
        }
        let looped: bool = reaches_back(&input.graph.edges, &from, &to);
        let has_link: bool = linked(&input.link_paths, &from, &to);
        let key: String = format!("{from} -> {to}");
        let using: String = match input.graph.user_of.get(&key) {
            Some(found) => found.clone(),
            None => String::new(),
        };
        let named: String = match input.graph.moved_of.get(&key) {
            Some(found) => found.clone(),
            None => using.clone(),
        };
        if using.is_empty() {
            continue;
        }
        if looped {
            let line: String = format!("uses {from} -> {to}");
            if !holds.contains(&line) {
                holds.insert(line.clone());
                kept.push(line.clone());
                added.push(AddedAllowLine {
                    line,
                    used_by: vec![using.clone()],
                    stood_before: vec![named.clone()],
                });
            }
        }
        if has_link {
            continue;
        }
        let line: String = format!("missing-link {from} -> {to}");
        if holds.contains(&line) {
            continue;
        }
        holds.insert(line.clone());
        kept.push(line.clone());
        added.push(AddedAllowLine {
            line,
            used_by: vec![using],
            stood_before: vec![named],
        });
    }
    return ReconcileAnswer {
        lines: kept,
        added,
        deleted: dropped,
    };
}

/// Whether a link stands at one folder's `uses/` entry after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linked({ from, to }) { return linkPaths.has(`${from}/uses/${lastSegment({ path: to })}`); }
/// ```
fn linked(
    link_paths: &OrderedStringSet,
    from: &str,
    to: &str,
) -> bool {
    let path: String = format!("{from}/uses/{}", last_segment(to));
    return link_paths.contains(&path);
}

/// Re-export the source prefix for callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOURCE_PREFIX = 'src/';
/// ```
pub fn reconcile_source_prefix() -> &'static str {
    return SOURCE_PREFIX;
}

/// Re-export one placement's carried source path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `src/${placement.source}`;
/// ```
pub fn reconcile_placement_source(placement: &AllowFilePlacement) -> String {
    return format!("{SOURCE_PREFIX}{}", placement.source);
}

/// Re-export the ordered map type for callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Map<string, string>;
/// ```
pub fn reconcile_empty_strings() -> OrderedStringMap<String> {
    return OrderedStringMap::new();
}
