//! What:
//!  Each target folder's index after a move,
//!  with the file list the move wrote there.
//! Why:
//!  A move of a whole folder plans one index for each target folder,
//!  merges split indexes into standing ones and declares child folders inside their parent's index.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-planning-the-indexes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { planIndexes } from './native-source-folder-move-planning-the-indexes.ts';
//! ```

/// Import the index list helpers.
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
    last_segment,
    read_text_or_missing,
    set_text_entry,
    targets_of,
};
use crate::source_move_index_one_target_folder::{
    TheIndexOfOneTargetFolderInput,
    the_index_of_one_target_folder,
};
use crate::source_move_index_split_folder_indexes::{
    TheIndexesOfTheFilesLeavingInput,
    the_indexes_of_the_files_leaving,
};
use crate::source_move_index_target_folder_files::{
    files_of_target_folder,
    files_standing_beside,
    index_report,
    merged_index,
    sentence_of_block,
    test_only_names_of,
};
/// Import the narrow records and refusal type.
use crate::source_move_index_types::{
    IndexReport,
    LeavingFiles,
    OneTargetsIndexAnswer,
    PlannedIndexes,
    SOURCE_PREFIX,
    SourceMoveIndexError,
    TargetBlock,
    TargetFolderFile,
};
use crate::source_placement::{
    FilePlacement,
    PlacementData,
    SplitIndexPlacement,
};
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::path::Path;

/// The inputs of every target folder's index planner.
pub struct PlanIndexesInput<'a> {
    /// The crate's root.
    pub crate_root: &'a Path,
    /// Every placed file,
    /// with the rule that placed it.
    pub placements: &'a [FilePlacement],
    /// Every target folder's block.
    pub blocks: &'a BTreeMap<String, TargetBlock>,
    /// Every source file's text after the move.
    pub new_source_text: &'a BTreeMap<String, String>,
    /// Each index the folder's own index was split into.
    pub split_indexes: &'a [SplitIndexPlacement],
    /// The shelf each target folder stands under.
    pub group: &'a TheGroupOfEachTargetFolder,
    /// The planning data.
    pub data: &'a PlacementData,
    /// The texts the move already rewrote.
    pub rewritten_texts: &'a BTreeMap<String, String>,
    /// The files the folder keeps,
    /// when a move of some files leaves it standing.
    pub leaving: Option<&'a LeavingFiles>,
}

/// Whether one index text already declares a child module by a whole-word `mod` line.
fn declares_module(
    text: &str,
    name: &str,
) -> bool {
    let needle: String = format!("mod {name};");
    let bytes: &[u8] = text.as_bytes();
    let mut at: usize = 0;
    while at + needle.len() <= bytes.len() {
        if text[at..at + needle.len()] == needle {
            let before_is_word: bool =
                at > 0 && (bytes[at - 1].is_ascii_alphanumeric() || bytes[at - 1] == b'_');
            if !before_is_word {
                return true;
            }
        }
        at += 1;
    }
    return false;
}

/// Each target folder's index,
/// with the file list the move writes there and the order both readings give.
pub fn plan_indexes(input: &PlanIndexesInput<'_>) -> Result<PlannedIndexes, SourceMoveIndexError> {
    let test_only: BTreeSet<String> = test_only_names_of(input.new_source_text);
    if let Some(leaving) = input.leaving
        && !leaving.the_folder_goes
    {
        let indexes = the_indexes_of_the_files_leaving(&TheIndexesOfTheFilesLeavingInput {
            crate_root: input.crate_root,
            placements: input.placements,
            blocks: input.blocks,
            new_source_text: input.new_source_text,
            group: input.group,
            rewritten_texts: input.rewritten_texts,
            leaving,
            test_only: &test_only,
        })?;
        return Ok(PlannedIndexes {
            reports: indexes.reports,
            texts: indexes.texts,
            merged: Vec::new(),
        });
    }
    // Each target folder's report and new index text.
    let mut reports: Vec<IndexReport> = Vec::new();
    let mut texts: Vec<(String, String)> = Vec::new();
    let mut merged: Vec<SplitIndexPlacement> = Vec::new();
    for target in targets_of(input.placements) {
        let one = the_index_of_one_target_folder(&TheIndexOfOneTargetFolderInput {
            target: &target,
            placements: input.placements,
            blocks: input.blocks,
            new_source_text: input.new_source_text,
            crate_root: input.crate_root,
            group: input.group,
            data: input.data,
            test_only: &test_only,
        })?;
        let found = match one {
            OneTargetsIndexAnswer::NoIndexForThisFolder => continue,
            OneTargetsIndexAnswer::Index(index) => index,
        };
        reports.push(found.report.clone());
        if let Some(text) = &found.text {
            set_text_entry(&mut texts, &found.report.path, text.clone());
        }
        merged.extend(found.merged);
    }
    for split in input.split_indexes {
        let path: String = format!("{SOURCE_PREFIX}{}", split.target);
        let block: Option<&TargetBlock> = input.blocks.get(&split.target_folder);
        let standing: Option<String> = read_text_or_missing(&input.crate_root.join(&path))?;
        let files: Vec<TargetFolderFile> = files_of_target_folder(
            input.placements,
            input.new_source_text,
            &split.target_folder,
            &test_only,
        );
        let writing: BTreeSet<String> = files.iter().map(|file| return file.name.clone()).collect();
        let beside: Vec<TargetFolderFile> = match &standing {
            Some(standing_text) => files_standing_beside(
                input.crate_root,
                &dirname(&path),
                &index_list_of(standing_text),
                &writing,
            )?,
            None => Vec::new(),
        };
        let own: Vec<(String, Vec<String>)> = match &standing {
            Some(standing_text) => doc_entries_of(standing_text),
            None => Vec::new(),
        };
        let carried: Vec<(String, Vec<String>)> = doc_entries_of(&split.text);
        let mut combined: Vec<TargetFolderFile> = files;
        combined.extend(beside);
        let written_order: Vec<String> = dependency_order(&combined);
        let mut entries: Vec<Vec<String>> = Vec::new();
        for name in &written_order {
            let held: Option<Vec<String>> =
                doc_entry_lines(&own, name).or_else(|| return doc_entry_lines(&carried, name));
            match held {
                Some(lines) => entries.push(lines),
                None => {
                    let sentence: String = sentence_of_block(block, name);
                    entries.push(vec![entry_line(name, &sentence)]);
                }
            }
        }
        let written: String = match &standing {
            None => split.text.clone(),
            Some(standing_text) => {
                merged_index(&index_with_entries(standing_text, &entries), &split.carried)
            }
        };
        set_text_entry(&mut texts, &path, written);
        reports.push(index_report(path, block, written_order, standing.is_some()));
    }
    // Each child folder that lands inside a target folder this move writes an index for.
    let snapshot: Vec<(String, String)> = texts.clone();
    for (path, text) in snapshot {
        let folder_path: String = dirname(&path);
        let folder: String = if folder_path.starts_with(SOURCE_PREFIX) {
            folder_path[SOURCE_PREFIX.len()..].to_string()
        } else {
            folder_path
        };
        for child in input.placements {
            if !child.target.ends_with("/mod.rs") || child.target == path {
                continue;
            }
            let inside: String = dirname(&child.target);
            if dirname(&inside) != folder {
                continue;
            }
            let name: String = last_segment(&inside);
            if declares_module(&text, &name) {
                continue;
            }
            let ending: &str = if text.ends_with('\n') { "" } else { "\n" };
            set_text_entry(
                &mut texts,
                &path,
                format!("{text}{ending}\npub mod {name};\n"),
            );
        }
    }
    return Ok(PlannedIndexes {
        reports,
        texts,
        merged,
    });
}
