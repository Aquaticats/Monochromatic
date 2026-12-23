//! What:
//!  One old index placed whole or split into one index for each target folder.
//! Why:
//!  A folder whose files go to several target folders owes one index to each of them,
//!  and a line the splitter cannot place or a folder with no opening sentence refuses the folder.
//!  An index whose every line declares an already moved child folder retires without carried lines.
//!  Captured from `native-source-folder-placement-splitting-a-folders-index.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { placeIndexFile, splitIndex } from './native-source-folder-placement-splitting-a-folders-index.ts';
//! ```

/// Import placement records,
/// errors and inputs.
use crate::source_placement::{
    FilePlacement,
    OneFilesPlacement,
    PlacementData,
    PlacementDataError,
    PlacementInputs,
    PlacementRow,
    SourceFile,
    SplitIndexPlacement,
};
/// Import the group record.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import old-index splitting and placement row helpers.
use crate::source_placement_one_files_placement::{
    OneFilePlacementInput,
    placement_row_of_one_file,
};
/// Import the writer that splits one old index across its target folders.
///
/// What:
///     `one_index_per_target_folder` reads one old index and answers one new index
///     for each target folder that receives material,
///     plus the refused lines and reported folders;
///     its sibling a line-by-line split in this file would repeat the carrier's rules.
/// Why:
///     a folder whose files go to several targets owes one index to each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { oneIndexPerTargetFolder } from './native-one-index-per-target-folder.ts';
/// ```
use crate::source_placement_old_index_writing::one_index_per_target_folder;
/// Import the directory part of a forward-slash path.
///
/// What:
///     `dirname_of` returns the folder part of a path,
///     `.` when the path has no separator;
///     its sibling in the standard library returns a `Path` instead of the forward-slash text.
/// Why:
///     the folder an index stands in is compared with the folder its `#[path]` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dirname } from 'node:path';
/// ```
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import the readers of what one old index declares and carries.
///
/// What:
///     `declared_modules_of` looks up the placement of each module an index names,
///     `preambles_of` reads each target folder's opening sentence,
///     `index_carries_nothing_but_child_folders` answers when the index may retire,
///     and `carried_lines_of` lists the `mod` and `use` lines of a new index's text;
///     their sibling writing these readings again here would drift from the split's own report.
/// Why:
///     the splitter needs the module placements,
///     preambles and carried lines to write each index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { carriedLinesOf, declaredModulesOf, indexCarriesNothingButChildFolders, preamblesOf } from './native-source-folder-placement-the-modules-an-old-index-declares.ts';
/// ```
use crate::source_placement_the_modules_an_old_index_declares::{
    carried_lines_of,
    declared_modules_of,
    index_carries_nothing_but_child_folders,
    preambles_of,
};
/// Import the helper that turns a row into a placed file.
///
/// What:
///     `target_of` builds the placed file's path,
///     module path and shelf from its row and group record,
///     or the refusal sentence;
///     its sibling a bare path join would skip the shelf and module path.
/// Why:
///     an index that stands whole takes a placement built from its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { targetOf } from './native-source-placement-the-path-a-placed-file-takes.ts';
/// ```
use crate::source_placement_the_path_a_placed_file_takes::target_of;
/// Import sorted collections for rows and folder lookups.
use std::collections::BTreeMap;

/// What splitting one old index answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SplitIndexAnswer = { indexes: SplitIndexPlacement[]; reported: string[]; oldParagraph: string } | { refusals: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SplitIndexAnswer {
    /// The new indexes,
    /// reported folders and old paragraph.
    Split {
        /// One new index per target folder receiving material.
        indexes: Vec<SplitIndexPlacement>,
        /// Every target folder the splitter reported.
        reported: Vec<String>,
        /// The old top doc paragraph kept whole.
        old_paragraph: String,
    },
    /// The sentences refusing the folder.
    Refusals(
        /// The one sentence per target folder that refused the split or the reading.
        Vec<String>,
    ),
}

/// Where one folder's own index goes:
/// whole,
/// split,
/// retired or refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexFilePlacement = { placement: FilePlacement } | { indexes: SplitIndexPlacement[]; reported: string[] } | { retired: true; children: string[] } | { refusals: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IndexFilePlacement {
    /// The index stands whole in one target folder.
    Placement(
        /// The placement of the index's file in its one target folder.
        FilePlacement,
    ),
    /// The index became one index for each listed target.
    Split {
        /// Each new index.
        indexes: Vec<SplitIndexPlacement>,
        /// Each reported target folder.
        reported: Vec<String>,
    },
    /// The index retires with the child folders it declared.
    Retired {
        /// The child folder names the index declared.
        children: Vec<String>,
    },
    /// The sentences refusing the index.
    Refusals(
        /// The one sentence per target folder that refused the split.
        Vec<String>,
    ),
}

/// Where one folder's own index goes,
/// and what it becomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeIndexFile({ data, decided, folder, files, placements, group, programCrate, sourceFolder, file }: ...): IndexFilePlacement
/// ```
pub fn place_index_file(
    data: &PlacementData,
    decided: &BTreeMap<String, PlacementRow>,
    folder: &str,
    files: &[SourceFile],
    placements: &[FilePlacement],
    group: &TheGroupOfEachTargetFolder,
    program_crate: &str,
    source_folder: &str,
    file: &SourceFile,
) -> Result<IndexFilePlacement, PlacementDataError> {
    // The index as a folder of its own, when every line declares an already moved child folder.
    if let Some(children) =
        index_carries_nothing_but_child_folders(data, file, placements)
    {
        return Ok(IndexFilePlacement::Retired {
            children,
        });
    }
    // The shared inputs for the row rules.
    let inputs = PlacementInputs {
        data,
        decided,
        group: Some(group),
        program_crate,
        source_folder,
    };
    // The declarations map is empty for an index placed alone.
    let declarations: BTreeMap<String, String> = BTreeMap::new();
    // Where the mover places this index.
    let answer: OneFilesPlacement = placement_row_of_one_file(
        &OneFilePlacementInput {
            inputs,
            folder,
            files,
            declarations: &declarations,
            file,
            chain: None,
            own: None,
            place_the_subject: None,
        },
    )?;
    match answer {
        OneFilesPlacement::ByItsOwnRules => {
            return Ok(IndexFilePlacement::Refusals(vec![format!(
                "'{}' is an index, and the rules of its own module place an index nowhere it could be split from, so this reading cannot say where it goes",
                file.path
            )]));
        }
        OneFilesPlacement::Refusal(message) => {
            return Ok(IndexFilePlacement::Refusals(vec![message]));
        }
        OneFilesPlacement::SplitsInto(_) => {
            let split_answer = split_index(file, placements, group, data)?;
            return match split_answer {
                SplitIndexAnswer::Refusals(messages) => {
                    Ok(IndexFilePlacement::Refusals(messages))
                }
                SplitIndexAnswer::Split {
                    indexes,
                    reported,
                    ..
                } => Ok(IndexFilePlacement::Split {
                    indexes,
                    reported,
                }),
            };
        }
        OneFilesPlacement::Row(row_answer) => {
            let target = target_of(
                file,
                &row_answer.row,
                &row_answer.rule,
                group,
                program_crate,
                source_folder,
            );
            return match target {
                Ok(placement) => Ok(IndexFilePlacement::Placement(placement)),
                Err(message) => Ok(IndexFilePlacement::Refusals(vec![message])),
            };
        }
    }
}

/// One old index read into one index for each target folder that receives a module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitIndex({ file, placements, group, data }: ...): SplitIndexAnswer
/// ```
pub fn split_index(
    file: &SourceFile,
    placements: &[FilePlacement],
    group: &TheGroupOfEachTargetFolder,
    data: &PlacementData,
) -> Result<SplitIndexAnswer, PlacementDataError> {
    // The declared module placements the splitter reads.
    let declared = declared_modules_of(file, placements, data);
    // Each target folder's opening sentence line.
    let preambles = preambles_of(placements, group);
    // The whole splitter answer for this old index.
    let answer = one_index_per_target_folder(
        &file.text,
        &dirname_of(&file.path),
        &declared,
        &preambles,
    );
    // The sentences refusing the folder.
    let mut refusals: Vec<String> = Vec::new();
    for finding in &answer.unsplit {
        refusals.push(finding.message.clone());
    }
    for report in &answer.reported_target_folders {
        if report.because == "no preamble" {
            refusals.push(report.message.clone());
        }
    }
    if !refusals.is_empty() {
        return Ok(SplitIndexAnswer::Refusals(refusals));
    }
    // One placed file for each target folder.
    let mut then_there: BTreeMap<String, &FilePlacement> = BTreeMap::new();
    for placement in placements {
        then_there
            .entry(placement.target_folder.clone())
            .or_insert(placement);
    }
    // The old paragraph and note kept on every index.
    let old_paragraph: String = answer.old_paragraph.clone();
    let old_note: String = answer.old_note_after_the_list.clone();
    // One index for each target folder receiving material.
    let mut indexes: Vec<SplitIndexPlacement> = Vec::new();
    for index in answer.indexes {
        // A placed file of the folder landing in this target folder.
        let there: &FilePlacement = match then_there.get(&index.target_folder) {
            Some(found) => found,
            None => {
                return Ok(SplitIndexAnswer::Refusals(vec![format!(
                    "The index of '{}' would write the target folder '{}', and no placed file of the folder lands there",
                    dirname_of(&file.path),
                    index.target_folder
                )]));
            }
        };
        indexes.push(SplitIndexPlacement {
            source: file.path.clone(),
            target_folder: index.target_folder.clone(),
            target: format!("{}/mod.rs", dirname_of(&there.target)),
            module_path: there.module_path.clone(),
            carried: carried_lines_of(&index.text),
            text: index.text,
            reexported_names: index.reexported_names,
            old_paragraph: old_paragraph.clone(),
            old_note_after_the_list: old_note.clone(),
        });
    }
    // Every target folder the splitter reported.
    let mut reported: Vec<String> = Vec::new();
    for report in &answer.reported_target_folders {
        reported.push(report.message.clone());
    }
    return Ok(SplitIndexAnswer::Split {
        indexes,
        reported,
        old_paragraph,
    });
}
