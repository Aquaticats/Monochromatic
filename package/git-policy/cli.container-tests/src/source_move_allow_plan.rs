//! What:
//!  The allow list's new text and the report a person reads after a move.
//! Why:
//!  The planner reads `layout-allow-list/folder-rule.txt` under the crate root,
//!  rewrites and reconciles every line,
//!  refuses stale lines and returns the new text with its report.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { planAllowList } from './native-source-folder-move-planning-the-allow-list.ts';
//! ```

/// Import filesystem reading for the allow-list file.
use std::fs;
/// Import paths for the crate root.
use std::path::Path;
/// Import the ordered collections.
use crate::source_move_allow_collections::{
    OrderedStringMap,
    OrderedStringSet,
};
/// Import the graph,
/// reconciliation and line readers.
use crate::source_move_allow_graph::{
    count_by_first_word,
    link_paths_now,
    post_move_folder_graph,
    report_added_lines,
};
/// What:
///  `allow_line` dispatches one allow-list line to the branch its first word names.
///  Its sibling a branch per line kind here would repeat that dispatch.
/// Why:
///  the planner rewrites every line of the allow list through that one entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = allowLine({ ... });
/// ```
use crate::source_move_allow_lines::allow_line;
/// What:
///  The allow-list report and plan records,
///  the line answer and result,
///  and the three input records the planner hands to the graph,
///  reconciliation and refuse steps.
///  Their sibling the wider source-move model would tie this planner to records it never reads.
/// Why:
///  `plan_allow_list` takes and returns these exact shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan: PlannedAllowList = { text, report };
/// ```
use crate::source_move_allow_model::{
    AddedAllowLine,
    AllowLineAnswer,
    AllowLineResult,
    PlanAllowListInput,
    PlannedAllowList,
    PostMoveFolderGraphInput,
    ReconcileUseLinesInput,
    RefuseLinesInput,
    RenamedAllowLine,
    AllowListReport,
};
/// What:
///  `reconcile_use_lines` adds the lines a split makes necessary,
///  and `refuse_lines_naming_a_folder_the_move_took_away` refuses a line about a folder the move left empty.
///  Their sibling `allow_line` only rewrites one line as it stands.
/// Why:
///  after a split some lines must be added and some removed,
///  which the per-line pass cannot decide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newText = reconcileUseLines({ ... }).text;
/// ```
use crate::source_move_allow_reconcile::{
    reconcile_use_lines,
    refuse_lines_naming_a_folder_the_move_took_away,
};
/// What:
///  `SourceFolderMoveRefusalError` is the authored move refusal the planner raises,
///  `folder_after_the_move` answers where one folder stands after the move,
///  `keep_first_of_each` keeps the first of each duplicate,
///  `sort_code_units` sorts by code units and `without_level` strips a source-root level.
///  Their sibling doing that text work here would disagree with the other allow-list readers.
/// Why:
///  the planner orders its lines,
///  names a folder's new place and refuses a stale line with those exact helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const next = sortCodeUnits(keepFirstOfEach(withoutLevel({ path, sourceRoot })));
/// ```
use crate::source_move_allow_text::{
    SourceFolderMoveRefusalError,
    folder_after_the_move,
    first_of_each as keep_first_of_each,
    sort_code_units,
    without_level,
};

/// What the folder rule's allow list becomes,
/// and what the move did to each line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function planAllowList(input) { ... }
/// ```
pub fn plan_allow_list(
    input: &PlanAllowListInput,
) -> Result<PlannedAllowList, SourceFolderMoveRefusalError> {
    let path = Path::new(&input.crate_root)
        .join("layout-allow-list")
        .join("folder-rule.txt");
    let text: String = fs::read_to_string(&path).map_err(|error| {
        return SourceFolderMoveRefusalError::new(format!(
            "layout-allow-list/folder-rule.txt could not be read: {error}"
        ));
    })?;
    let lines: Vec<String> = text
        .split('\n')
        .map(|line| return line.to_string())
        .collect();
    let found_header_end: Option<usize> = lines.iter().position(|line| {
        return !line.is_empty() && !line.starts_with('#');
    });
    let header: Vec<String> = match found_header_end {
        Some(header_end) => lines[..header_end].to_vec(),
        None => lines[..lines.len().saturating_sub(1)].to_vec(),
    };
    let data_source: &[String] = match found_header_end {
        Some(header_end) => &lines[header_end..],
        None => &lines[lines.len().saturating_sub(1)..],
    };
    let data: Vec<String> = data_source
        .iter()
        .filter(|line| return !line.is_empty())
        .cloned()
        .collect();
    let mut kept: Vec<String> = Vec::new();
    let mut renamed: Vec<RenamedAllowLine> = Vec::new();
    let mut emptied: Vec<String> = Vec::new();
    let mut added: Vec<AddedAllowLine> = Vec::new();
    for line in &data {
        let mut options = crate::source_move_allow_model::AllowLineOptions {
            line: line.clone(),
            old_folder: input.old_folder.clone(),
            source_folder: input.source_folder.clone(),
            placements: input.placements.clone(),
            links: input.links.clone(),
            old_source_text: input.old_source_text.clone(),
            new_source_text: input.new_source_text.clone(),
            folder_paths: input.folder_paths.clone(),
            module_paths: input.module_paths.clone(),
            crate_root: input.crate_root.clone(),
            source_root: input.source_root.clone(),
            group: input.group.clone(),
            split_indexes: input.split_indexes.clone(),
            level_take: input.level_take,
        };
        options.line = line.clone();
        let next: AllowLineResult = allow_line(&options)?;
        let answer: AllowLineAnswer = match next {
            AllowLineResult::NotThisLine(_) => {
                kept.push(line.clone());
                continue;
            }
            AllowLineResult::Answered(found) => found,
        };
        if answer.lines.is_empty() {
            emptied.push(line.clone());
            continue;
        }
        if answer.lines[0] != *line {
            renamed.push(RenamedAllowLine {
                from: line.clone(),
                to: answer.lines.clone(),
            });
        }
        kept.extend(answer.lines.clone());
        added.extend(answer.added.clone());
    }
    let without_the_level = |line: &String| -> String {
        if !input.level_take {
            return line.clone();
        }
        let under_src: String = line.replace(
            &format!("src/{}/", input.source_root),
            "src/",
        );
        return under_src.replace(
            &format!("{}/", input.source_root),
            "",
        );
    };
    let link_paths_now_values: Vec<String> = match link_paths_now(Path::new(&input.crate_root)) {
        Ok(found) => found,
        Err(error) => {
            return Err(SourceFolderMoveRefusalError::new(format!(
                "layout-allow-list/folder-rule.txt could not be read: {error}"
            )));
        }
    };
    let mut link_paths: OrderedStringSet = OrderedStringSet::new();
    for link_path in &link_paths_now_values {
        let mut found: Option<String> = None;
        for link in &input.links {
            if link.from == *link_path {
                found = Some(link.to.clone());
                break;
            }
        }
        match found {
            Some(new_path) => {
                link_paths.insert(new_path);
            }
            None => {
                let kept_path: String = if input.level_take {
                    without_level(link_path, &input.source_root)
                } else {
                    link_path.clone()
                };
                link_paths.insert(kept_path);
            }
        }
    }
    for link in &input.links {
        link_paths.insert(link.to.clone());
    }
    let mut target_paths: OrderedStringSet = OrderedStringSet::new();
    for folder_path in input.folder_paths.values() {
        target_paths.insert(format!("src/{folder_path}"));
    }
    let kept_with_level: Vec<String> = kept
        .iter()
        .map(without_the_level)
        .collect();
    let graph = post_move_folder_graph(&PostMoveFolderGraphInput {
        placements: input.placements.clone(),
        new_source_text: input.new_source_text.clone(),
        level_take: input.level_take,
        source_root: input.source_root.clone(),
        unlinked: OrderedStringSet::from_values(&input.removed),
    });
    let reconciled = reconcile_use_lines(&ReconcileUseLinesInput {
        lines: kept_with_level,
        graph: crate::source_move_allow_model::ReconcileGraph {
            edges: graph.edges.clone(),
            user_of: graph.user_of.clone(),
            moved_of: graph.moved_of.clone(),
        },
        target_paths,
        link_paths,
    });
    let used_lines: Vec<String> = reconciled.lines.clone();
    added.extend(reconciled.added.clone());
    emptied.extend(reconciled.deleted.clone());
    let mut stood_on: OrderedStringMap<String> = OrderedStringMap::new();
    for entry in &renamed {
        for line in &entry.to {
            stood_on.insert(
                without_the_level(line),
                without_the_level(&entry.from),
            );
        }
    }
    let old_path: String = folder_after_the_move(
        &format!("src/{}", input.source_folder),
        input.level_take,
        &input.source_root,
    );
    refuse_lines_naming_a_folder_the_move_took_away(&RefuseLinesInput {
        lines: used_lines.clone(),
        stood_on,
        placements: input.placements.clone(),
        removed: input.removed.clone(),
        old_source_text: input.old_source_text.clone(),
        old_path,
        level_take: input.level_take,
        source_root: input.source_root.clone(),
    })?;
    let mut held: OrderedStringSet = OrderedStringSet::new();
    for line in &used_lines {
        held.insert(without_the_level(line));
    }
    let mut sorted: Vec<String> = held.iter().cloned().collect();
    sort_code_units(&mut sorted);
    let mut stood: OrderedStringSet = OrderedStringSet::new();
    for line in &data {
        stood.insert(without_the_level(line));
    }
    let mut renamed_once: Vec<RenamedAllowLine> = Vec::new();
    for entry in &renamed {
        let mapped: Vec<String> = entry
            .to
            .iter()
            .map(without_the_level)
            .filter(|line| {
                return held.contains(line) && !stood.contains(line);
            })
            .collect();
        renamed_once.push(RenamedAllowLine {
            from: entry.from.clone(),
            to: keep_first_of_each(&mapped),
        });
    }
    let mut deleted: Vec<String> = emptied.clone();
    for entry in &renamed_once {
        if entry.to.is_empty() {
            deleted.push(entry.from.clone());
        }
    }
    let mut header_and_lines: Vec<String> = header.clone();
    header_and_lines.extend(sorted.clone());
    let next_text: String = format!("{}\n", header_and_lines.join("\n"));
    let mut added_with_level: Vec<AddedAllowLine> = Vec::new();
    for entry in &added {
        added_with_level.push(AddedAllowLine {
            line: without_the_level(&entry.line),
            used_by: entry.used_by.clone(),
            stood_before: entry.stood_before.clone(),
        });
    }
    let kept_renamed: Vec<RenamedAllowLine> = renamed_once
        .into_iter()
        .filter(|entry| return !entry.to.is_empty())
        .collect();
    let report = AllowListReport {
        path: "layout-allow-list/folder-rule.txt".to_string(),
        before_lines: data.len(),
        after_lines: sorted.len(),
        before_by_first_word: count_by_first_word(&data),
        after_by_first_word: count_by_first_word(&sorted),
        renamed: kept_renamed,
        deleted,
        added: report_added_lines(&added_with_level, &held, &stood),
    };
    return Ok(PlannedAllowList {
        path: "layout-allow-list/folder-rule.txt".to_string(),
        text: next_text,
        report,
    });
}
