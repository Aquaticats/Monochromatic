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
use crate::module_index_old_index_reading::parse_old_index;
use crate::module_index_one_index_per_target_folder::{
    DeclaredModulePlacement,
    OneIndexPerTargetFolderOptions,
    one_index_per_target_folder,
};
use crate::module_index_parts::OldItem;
/// Import the source-placement splitter and preambles reader.
use crate::source_move_index_dependency_order::dependency_order;
use crate::source_move_index_file_list::{
    doc_entries_of,
    doc_entry_lines,
    entry_line,
    index_list_of,
    index_with_entries,
};
use crate::source_move_index_files_and_paths::{
    dirname,
    read_text_or_missing,
    set_text_entry,
    sort_utf16,
};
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
use crate::source_placement::FilePlacement;
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
use crate::source_placement_the_modules_an_old_index_declares::preambles_of;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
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
