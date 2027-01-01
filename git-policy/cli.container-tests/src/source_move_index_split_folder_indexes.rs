//! What:
//!  The indexes of a folder whose files leave it:
//!  the new index of each target folder and the rewritten index the folder keeps.
//! Why:
//!  Each target folder gains its own index,
//!  while the standing folder keeps its top doc and loses only the lines of the files that leave.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-indexes-of-a-split-folder.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { theIndexesOfTheFilesLeaving } from './native-source-folder-move-the-indexes-of-a-split-folder.ts';
//! ```

/// Import the module index splitter,
/// carried lines and parser.
use crate::module_index_carried_items::carried_items_of;
/// What:
///  `parse_old_index` reads one old index's whole text into the items a new index is built from.
///  Its sibling `carried_items_of` only extracts the items a split carries.
/// Why:
///  the splitter reads the old index once before splitting it across target folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = parseOldIndex(text);
/// ```
use crate::module_index_old_index_reading::parse_old_index;
/// What:
///  `DeclaredModulePlacement` is one placed module with its target folder and module,
///  `OneIndexPerTargetFolderOptions` is what one index per target folder is built from,
///  and `one_index_per_target_folder` splits one old index across its target folders.
///  Their sibling `parse_old_index` reads the old index rather than writing the new ones.
/// Why:
///  the splitter hands the old index to that function and reads its answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const indexes = oneIndexPerTargetFolder({ ... });
/// ```
use crate::module_index_one_index_per_target_folder::{
    DeclaredModulePlacement,
    OneIndexPerTargetFolderOptions,
    one_index_per_target_folder,
};
/// What:
///  `OldItem` is one item of an old index's parsed text:
///  a `mod` declaration or a `use` block with its lines and module.
///  Its sibling `OldIndex` holds every item of one index in file order.
/// Why:
///  the splitter carries each parsed item to its target folder or refuses it by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const item: OldItem = parsed.items[0];
/// ```
use crate::module_index_parts::OldItem;
/// Import the source-placement splitter and preambles reader.
use crate::source_move_index_dependency_order::dependency_order;
/// What:
///  The index list helpers:
///  `doc_entries_of` reads an index's doc list,
///  `doc_entry_lines` and `entry_line` build one entry's lines,
///  `index_list_of` reads the listed names
///  and `index_with_entries` writes a replaced list.
///  Their sibling `index_with_list` takes an order rather than entries.
/// Why:
///  the leaving-folder indexes are written with these list edits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const next = indexWithEntries({ text, entries });
/// ```
use crate::source_move_index_file_list::{
    doc_entries_of,
    doc_entry_lines,
    entry_line,
    index_list_of,
    index_with_entries,
};
/// What:
///  `dirname` is one path's folder,
///  `read_text_or_missing` reads a file that may be absent,
///  `set_text_entry` sets one entry keeping its position
///  and `sort_utf16` sorts strings by their UTF-16 code units.
///  Their sibling the target folder's helpers describe finished indexes.
/// Why:
///  the planner reads the standing folder's index and keeps its text entries in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = readTextOrMissing({ path });
/// ```
use crate::source_move_index_files_and_paths::{
    dirname,
    read_text_or_missing,
    set_text_entry,
    sort_utf16,
};
/// What:
///  The target folder's file and index helpers:
///  `files_of_target_folder` lists the files a target folder holds,
///  `files_standing_beside` lists the files an index still lists beside it,
///  `index_report` describes one index,
///  `merged_index` appends carried lines to a standing index
///  and `sentence_of_block` reads a target block's sentence for one file.
///  Their sibling `source_move_index_file_list` edits the index text itself.
/// Why:
///  the planner builds its reports and merged texts from these answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = filesOfTargetFolder({ ... });
/// ```
use crate::source_move_index_target_folder_files::{
    files_of_target_folder,
    files_standing_beside,
    index_report,
    merged_index,
    sentence_of_block,
};
/// Import the narrow records and refusal type.
use crate::source_move_index_types::{
    IndexReport,
    LeavingFiles,
    SourceMoveIndexError,
    TargetBlock,
    TargetFolderFile,
    TheIndexesAnswer,
};
/// What:
///  `FilePlacement` is one placed file's source,
///  target folder and module.
///  Its sibling `PlacementAnswer` holds every placement of one read.
/// Why:
///  the leaving files' target folders decide where each old index item lands.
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
///  each leaving file's index sentence is chosen from the group record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const group: TheGroupOfEachTargetFolder = { ... };
/// ```
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// What:
///  `preambles_of` lists the preamble lines each target folder's index starts with.
///  Its sibling `carried_lines_of` lists the lines an old index carries to another folder.
/// Why:
///  each leaving file's index starts with its target folder's preambles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const preambles = preamblesOf({ placements, group });
/// ```
use crate::source_placement_the_modules_an_old_index_declares::preambles_of;
/// What:
///  `BTreeMap` is a sorted map from one target folder to its index text or report.
///  Its sibling `HashMap` would give those entries no stable order.
/// Why:
///  the leaving files' indexes are collected keyed by target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reports = new Map<string, IndexReport>();
/// ```
use std::collections::BTreeMap;
/// What:
///  `BTreeSet` is a sorted set of written names or folders.
///  Its sibling `HashSet` would give those names no stable order.
/// Why:
///  the planner keeps each written folder once while it splits the index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = new Set<string>();
/// ```
use std::collections::BTreeSet;
/// What:
///  `Path` is a borrowed filesystem path.
///  Its sibling `PathBuf` is owned and would outlive the call that built it.
/// Why:
///  the input holds the crate root as a borrowed path for the one plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateRoot: string = '...';
/// ```
use std::path::Path;

/// The inputs of the leaving-folder indexes planner.
pub struct TheIndexesOfTheFilesLeavingInput<'a> {
    /// The crate's root.
    pub crate_root: &'a Path,
    /// Every placed file,
    /// with the rule that placed it.
    pub placements: &'a [FilePlacement],
    /// Every target folder's block.
    pub blocks: &'a BTreeMap<String, TargetBlock>,
    /// Every source file's text after the move.
    pub new_source_text: &'a BTreeMap<String, String>,
    /// The shelf each target folder stands under.
    pub group: &'a TheGroupOfEachTargetFolder,
    /// The texts the move already rewrote.
    pub rewritten_texts: &'a BTreeMap<String, String>,
    /// The files the folder keeps.
    pub leaving: &'a LeavingFiles,
    /// The paths only tests compile.
    pub test_only: &'a BTreeSet<String>,
}

/// The lines the old folder's index loses.
fn lost_line_numbers(
    parsed: &crate::module_index_parts::ParsedOldIndex,
    leaving: &LeavingFiles,
) -> BTreeSet<usize> {
    // The one-based line numbers that leave.
    let mut lost: BTreeSet<usize> = BTreeSet::new();
    for item in &parsed.items {
        match item {
            OldItem::Mod {
                line,
                block,
                name,
                ..
            } => {
                if !leaving.modules.contains(name) {
                    continue;
                }
                let first: usize = line.saturating_sub(block.len());
                for at in first..=*line {
                    lost.insert(at);
                }
            }
            OldItem::Use {
                line,
                block,
                lines,
                ..
            } => {
                let whole: String = lines.join("\n");
                let named: bool = leaving
                    .modules
                    .iter()
                    .any(|module| return whole.contains(&format!("{module}::")));
                if !named {
                    continue;
                }
                let first: usize = line.saturating_sub(block.len());
                let last: usize = line + lines.len() - 1;
                for at in first..=last {
                    lost.insert(at);
                }
            }
        }
    }
    return lost;
}

/// The indexes of a folder whose files leave it.
pub fn the_indexes_of_the_files_leaving(
    input: &TheIndexesOfTheFilesLeavingInput<'_>
) -> Result<TheIndexesAnswer, SourceMoveIndexError> {
    // The placements of the files that leave.
    let mut leaving_placements: Vec<FilePlacement> = Vec::new();
    for placement in input.placements {
        if input.leaving.sources.contains(&placement.source) {
            leaving_placements.push(placement.clone());
        }
    }
    let old_index_path: String = format!("src/{}/mod.rs", input.leaving.folder);
    let old_text: Option<String> = read_text_or_missing(&input.crate_root.join(&old_index_path))?;
    let old_standing: String = match old_text {
        Some(found) => found,
        None => {
            return Ok(TheIndexesAnswer {
                reports: Vec::new(),
                texts: Vec::new(),
            });
        }
    };
    let old_next: String = match input.rewritten_texts.get(&old_index_path) {
        Some(found) => found.clone(),
        None => old_standing,
    };
    let parsed = parse_old_index(&old_next);
    // The placement of each module that leaves,
    // keyed by the module's name.
    let mut leaving_modules: BTreeMap<String, DeclaredModulePlacement> = BTreeMap::new();
    for placement in &leaving_placements {
        leaving_modules.insert(
            placement.module.clone(),
            DeclaredModulePlacement {
                target_folder: placement.target_folder.clone(),
                target_module: placement.target_module.clone(),
                module_path: None,
                a_folder_of_its_own: false,
            },
        );
    }
    let carried = carried_items_of(&parsed, &leaving_modules, &[], "");
    let mut reports: Vec<IndexReport> = Vec::new();
    let mut texts: Vec<(String, String)> = Vec::new();
    // The target folders the files leave for,
    // in code unit order.
    let mut targets: Vec<String> = Vec::new();
    for placement in &leaving_placements {
        if !targets.contains(&placement.target_folder) {
            targets.push(placement.target_folder.clone());
        }
    }
    sort_utf16(&mut targets);
    for target in &targets {
        let index_placement: &FilePlacement = match leaving_placements
            .iter()
            .find(|placement| return placement.target_folder == *target)
        {
            Some(found) => found,
            None => continue,
        };
        let path: String = format!("src/{}/mod.rs", dirname(&index_placement.target));
        let block: Option<&TargetBlock> = input.blocks.get(target);
        let files: Vec<TargetFolderFile> = files_of_target_folder(
            input.placements,
            input.new_source_text,
            target,
            input.test_only,
        );
        let writing: BTreeSet<String> = files.iter().map(|file| return file.name.clone()).collect();
        let standing: Option<String> = read_text_or_missing(&input.crate_root.join(&path))?;
        let standing_text: String = match standing {
            Some(found) => found,
            None => {
                let preambles: BTreeMap<String, Vec<String>> =
                    preambles_of(&leaving_placements, input.group);
                let split = one_index_per_target_folder(&OneIndexPerTargetFolderOptions {
                    text: &old_next,
                    folder: &input.leaving.folder,
                    placements: &leaving_modules,
                    preambles: &preambles,
                });
                if let Some(reported) = split
                    .reported_target_folders
                    .iter()
                    .find(|report| return report.target_folder == *target)
                {
                    return Err(SourceMoveIndexError::Refusal(reported.message.clone()));
                }
                let one = match split
                    .indexes
                    .into_iter()
                    .find(|index| return index.target_folder == *target)
                {
                    Some(found) => found,
                    None => {
                        return Err(SourceMoveIndexError::Refusal(format!(
                            "the file {} lands in the target folder '{}', and the index read from '{}/mod.rs' placed no line there",
                            index_placement.source, target, input.leaving.folder
                        )));
                    }
                };
                set_text_entry(&mut texts, &path, one.text);
                reports.push(index_report(path, block, dependency_order(&files), true));
                continue;
            }
        };
        let listed: Vec<String> = index_list_of(&standing_text);
        let beside: Vec<TargetFolderFile> =
            files_standing_beside(input.crate_root, &dirname(&path), &listed, &writing)?;
        let mut combined: Vec<TargetFolderFile> = files;
        combined.extend(beside);
        let written_order: Vec<String> = dependency_order(&combined);
        let own: Vec<(String, Vec<String>)> = doc_entries_of(&standing_text);
        let mut entries: Vec<Vec<String>> = Vec::new();
        for name in &written_order {
            match doc_entry_lines(&own, name) {
                Some(lines) => entries.push(lines),
                None => {
                    let sentence: String = sentence_of_block(block, name);
                    entries.push(vec![entry_line(name, &sentence)]);
                }
            }
        }
        // The carried lines for this target,
        // in the old body's order.
        let mut items: Vec<(usize, Vec<String>)> = Vec::new();
        for carried_mod in &carried.mods {
            if carried_mod.target_folder == *target {
                items.push((carried_mod.order, carried_mod.lines.clone()));
            }
        }
        for carried_use in &carried.uses {
            if carried_use.target_folder == *target {
                items.push((carried_use.order, carried_use.lines.clone()));
            }
        }
        items.sort_by(|left, right| return left.0.cmp(&right.0));
        let mut carried_lines: Vec<String> = Vec::new();
        for (_, lines) in items {
            carried_lines.extend(lines);
        }
        let written: String = merged_index(
            &index_with_entries(&standing_text, &entries),
            &carried_lines,
        );
        set_text_entry(&mut texts, &path, written);
        reports.push(index_report(path, block, written_order, true));
    }
    let lost: BTreeSet<usize> = lost_line_numbers(&parsed, input.leaving);
    let mut kept: Vec<String> = Vec::new();
    for (position, line) in old_next.split('\n').enumerate() {
        if !lost.contains(&(position + 1)) {
            kept.push(line.to_string());
        }
    }
    let mut entries: Vec<Vec<String>> = Vec::new();
    for entry in &parsed.entries {
        let leaves: bool = match &entry.file {
            Some(file) => input
                .leaving
                .sources
                .contains(&format!("{}/{file}", input.leaving.folder)),
            None => false,
        };
        if !leaves {
            entries.push(entry.lines.clone());
        }
    }
    let kept_text: String = index_with_entries(&kept.join("\n"), &entries);
    set_text_entry(&mut texts, &old_index_path, kept_text);
    return Ok(TheIndexesAnswer {
        reports,
        texts,
    });
}
