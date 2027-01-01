//! What:
//!  The index one target folder gets from a move:
//!  a rewritten moved index,
//!  or a standing index merged with every index the move lands there.
//! Why:
//!  One target folder can receive one index or several,
//!  and its list must stand in the dependency order of every file it holds.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-index-of-one-target-folder.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { theIndexOfOneTargetFolder } from './native-source-folder-move-the-index-of-one-target-folder.ts';
//! ```

/// Import the index list helpers.
use crate::module_index_text_units::utf16_len;
/// Import the carried-lines helper and the old splitter.
use crate::source_move_index_dependency_order::dependency_order;
/// What:
///  The index list helpers:
///  `doc_entries_of` reads an index's doc list,
///  `doc_entry_lines` and `entry_line` build one entry's lines,
///  `index_list_of` reads the listed names,
///  `index_with_entries` and `index_with_list` write a replaced list
///  and `set_doc_entry` replaces one doc entry.
///  Their sibling `index_report` only describes an index rather than editing its text.
/// Why:
///  one target folder's index is written with these list edits.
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
    index_with_list,
    set_doc_entry,
};
/// What:
///  `dirname` is one path's folder,
///  `last_segment` its final segment,
///  `read_text` reads a file that must stand
///  and `read_text_or_missing` reads one that may be absent.
///  Their sibling `Path::join` only builds a path without reading it.
/// Why:
///  the index planner reads the standing folder's index and its files' paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = readTextOrMissing({ path });
/// ```
use crate::source_move_index_files_and_paths::{
    dirname,
    last_segment,
    read_text,
    read_text_or_missing,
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
///  the planner builds its report and its merged text from these answers.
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
    OneTargetsIndex,
    OneTargetsIndexAnswer,
    SourceMoveIndexError,
    TargetBlock,
    TargetFolderFile,
};
/// What:
///  `FilePlacement` is one placed file's source and target,
///  `PlacementData` is the planning data behind it and `SourceFile` is one source file the move walks.
///  Their sibling `PlacementAnswer` holds the whole answer one read produced.
/// Why:
///  the planner reads the placement rows and the folder's source files together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const data = readPlacementData({ path }); const files: SourceFile[] = tree.files;
/// ```
use crate::source_placement::{
    FilePlacement,
    PlacementData,
    SourceFile,
};
/// What:
///  `TheGroupOfEachTargetFolder` is the recorded group of every target folder a move writes to.
///  Its sibling `FilePlacement` carries one file's shelf rather than each folder's group.
/// Why:
///  the splitter chooses the index's group sentence from that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const group: TheGroupOfEachTargetFolder = { ... };
/// ```
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// What:
///  `SplitIndexAnswer` is what splitting the folder's index answered,
///  and `split_index` splits it into the indexes its target folders hold.
///  Their sibling `carried_lines_of` only lists the lines a split carries.
/// Why:
///  one target folder's index is the answer of that splitter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer: SplitIndexAnswer = splitIndex({ ... });
/// ```
use crate::source_placement_splitting_a_folders_index::{
    SplitIndexAnswer,
    split_index,
};
/// What:
///  `carried_lines_of` lists the lines of an old index a split carries to another folder.
///  Its sibling `preambles_of` lists the preambles each target folder's index starts with.
/// Why:
///  the planner appends those carried lines to a standing index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const carried = carriedLinesOf({ text });
/// ```
use crate::source_placement_the_modules_an_old_index_declares::carried_lines_of;
/// What:
///  `BTreeMap` is a sorted map from one folder or name to its list or text.
///  Its sibling `HashMap` would give those entries no stable order.
/// Why:
///  the target folders' reports and files are keyed in sorted order.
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
///  the planner keeps each merged index path once while it merges.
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

/// The inputs of one target folder's index planner.
pub struct TheIndexOfOneTargetFolderInput<'a> {
    /// The target folder the line names.
    pub target: &'a str,
    /// Every placed file,
    /// with the rule that placed it.
    pub placements: &'a [FilePlacement],
    /// Every target folder's block,
    /// keyed by the folder's path under `src/`.
    pub blocks: &'a BTreeMap<String, TargetBlock>,
    /// Every source file's text after the move,
    /// keyed by the path it stood at.
    pub new_source_text: &'a BTreeMap<String, String>,
    /// The crate's root.
    pub crate_root: &'a Path,
    /// The shelf each target folder stands under.
    pub group: &'a TheGroupOfEachTargetFolder,
    /// The planning data.
    pub data: &'a PlacementData,
    /// The paths only tests compile.
    pub test_only: &'a BTreeSet<String>,
}

/// The index one target folder gets from this move.
pub fn the_index_of_one_target_folder(
    input: &TheIndexOfOneTargetFolderInput<'_>
) -> Result<OneTargetsIndexAnswer, SourceMoveIndexError> {
    // Every index this move lands in the target folder.
    let mut indexes_here: Vec<&FilePlacement> = Vec::new();
    for placement in input.placements {
        if placement.target_folder == input.target && placement.target.ends_with("/mod.rs") {
            indexes_here.push(placement);
        }
    }
    if indexes_here.is_empty() {
        return Ok(OneTargetsIndexAnswer::NoIndexForThisFolder);
    }
    // The index read from the target folder's own source folder first,
    // and otherwise the shallowest source path.
    indexes_here.sort_by(|left, right| {
        let left_is_folder: bool = last_segment(&dirname(&left.source)) == input.target;
        let right_is_folder: bool = last_segment(&dirname(&right.source)) == input.target;
        if left_is_folder != right_is_folder {
            if left_is_folder {
                return std::cmp::Ordering::Less;
            }
            return std::cmp::Ordering::Greater;
        }
        return utf16_len(&left.source).cmp(&utf16_len(&right.source));
    });
    let index_moved: &FilePlacement = indexes_here[0];
    // The other indexes that land in the same target folder.
    let mut other_indexes: Vec<&FilePlacement> = Vec::new();
    for placement in &indexes_here {
        if !std::ptr::eq(*placement, index_moved) {
            other_indexes.push(*placement);
        }
    }
    // The files of the target folder after the move.
    let files: Vec<TargetFolderFile> = files_of_target_folder(
        input.placements,
        input.new_source_text,
        input.target,
        input.test_only,
    );
    let block: Option<&TargetBlock> = input.blocks.get(input.target);
    let path: String = format!("src/{}", index_moved.target);
    // The index the target folder already holds.
    let standing: Option<String> = if index_moved.source == index_moved.target {
        None
    } else {
        read_text_or_missing(&input.crate_root.join(&path))?
    };
    if standing.is_some() || !other_indexes.is_empty() {
        // The index whose top doc and list the merge reads.
        let base: String = match &standing {
            Some(found) => found.clone(),
            None => read_text(&input.crate_root.join("src").join(&index_moved.source))?,
        };
        // Every index this merge replaces.
        let mut replacing: Vec<&FilePlacement> = Vec::new();
        if standing.is_none() {
            replacing.extend(other_indexes.iter().cloned());
        } else {
            replacing.push(index_moved);
            replacing.extend(other_indexes.iter().cloned());
        }
        // Each split index this merge carries into the target folder.
        let mut carried: Vec<crate::source_placement::SplitIndexPlacement> = Vec::new();
        for each in replacing {
            let text: String = read_text(&input.crate_root.join("src").join(&each.source))?;
            let file = SourceFile {
                path: each.source.clone(),
                module: each.module.clone(),
                text,
                sidecar: false,
                test_target: false,
                declared_by: Vec::new(),
            };
            let split: SplitIndexAnswer =
                match split_index(&file, input.placements, input.group, input.data) {
                    Ok(found) => found,
                    Err(error) => {
                        return Err(SourceMoveIndexError::PlacementData(error));
                    }
                };
            let indexes: Vec<crate::source_placement::SplitIndexPlacement> = match split {
                SplitIndexAnswer::Refusals(refusals) => {
                    return Err(SourceMoveIndexError::Refusal(refusals.join("\n")));
                }
                SplitIndexAnswer::Split {
                    indexes,
                    ..
                } => indexes,
            };
            if let Some(one) = indexes
                .into_iter()
                .find(|index| return index.target_folder == input.target)
            {
                carried.push(one);
            }
        }
        // The names this move writes into the folder.
        let writing: BTreeSet<String> = files.iter().map(|file| return file.name.clone()).collect();
        let listed: Vec<String> = index_list_of(&base);
        let beside: Vec<TargetFolderFile> =
            files_standing_beside(input.crate_root, &dirname(&path), &listed, &writing)?;
        let mut combined: Vec<TargetFolderFile> = files;
        combined.extend(beside);
        let written_order: Vec<String> = dependency_order(&combined);
        let own: Vec<(String, Vec<String>)> = doc_entries_of(&base);
        let mut carried_entries: Vec<(String, Vec<String>)> = Vec::new();
        for one in &carried {
            for (name, lines) in doc_entries_of(&one.text) {
                set_doc_entry(&mut carried_entries, &name, lines);
            }
        }
        let mut entries: Vec<Vec<String>> = Vec::new();
        for name in &written_order {
            let held: Option<Vec<String>> = doc_entry_lines(&own, name)
                .or_else(|| return doc_entry_lines(&carried_entries, name));
            match held {
                Some(lines) => entries.push(lines),
                None => {
                    let sentence: String = sentence_of_block(block, name);
                    entries.push(vec![entry_line(name, &sentence)]);
                }
            }
        }
        // The lines each merged split carries after the base index.
        let mut carried_lines: Vec<String> = Vec::new();
        for one in &carried {
            carried_lines.extend(carried_lines_of(&one.text));
        }
        let text: String = merged_index(&index_with_entries(&base, &entries), &carried_lines);
        let report: IndexReport = index_report(path, block, written_order, true);
        return Ok(OneTargetsIndexAnswer::Index(OneTargetsIndex {
            report,
            text: Some(text),
            merged: carried,
        }));
    }
    // The moved index's text as the move rewrote it.
    let text: String = match input
        .new_source_text
        .get(&format!("src/{}", index_moved.source))
    {
        Some(found) => found.clone(),
        None => read_text(&input.crate_root.join("src").join(&index_moved.source))?,
    };
    let written_order: Vec<String> = dependency_order(&files);
    let listed: Vec<String> = index_list_of(&text);
    let wrong: bool = listed.len() != written_order.len()
        || written_order.iter().enumerate().any(|(position, name)| {
            return listed.get(position) != Some(name);
        });
    let report: IndexReport = index_report(path, block, written_order.clone(), wrong);
    if !wrong {
        return Ok(OneTargetsIndexAnswer::Index(OneTargetsIndex {
            report,
            text: None,
            merged: Vec::new(),
        }));
    }
    let written: String = index_with_list(&text, &written_order, block);
    return Ok(OneTargetsIndexAnswer::Index(OneTargetsIndex {
        report,
        text: Some(written),
        merged: Vec::new(),
    }));
}
