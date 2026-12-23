//! What:
//!  Placing every file of one source folder by the data and the placement rules.
//! Why:
//!  The two passes place non-index files first so each index reads their placements,
//!  then answer every file in the walk's order.
//!  A split index writes one index per target folder and removes the old index.
//!  Captured from `native-source-folder-placement-placing-a-folders-files.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { placeSourceFiles } from './native-source-folder-placement-placing-a-folders-files.ts';
//! ```

/// Import the placement records,
/// errors and shared inputs.
use crate::source_placement::{
    FilePlacement,
    OneFilesPlacement,
    PlacementAnswer,
    PlacementData,
    PlacementDataError,
    PlacementInputs,
    PlacementResult,
    PlacementRow,
    RefusedFile,
    RetiredIndexTopDoc,
    SourceFile,
    SplitIndexPlacement,
};
/// Import the group record.
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
/// Import the old top doc helper and index placement reader.
use crate::source_placement_old_index_parse::the_top_doc_without_the_list;
/// Import the reader that answers where one file goes.
///
/// What:
///     `OneFilePlacementInput` is the record of one file's walk inputs,
///     and `placement_row_of_one_file` answers its row,
///     split,
///     refusal or own rules;
///     its sibling repeating those rules here would drift from the single reading.
/// Why:
///     every non-index file of the folder takes the one placement the rules answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placementRowOfOneFile, type OneFilePlacementInput } from './native-source-placement-one-files-placement.ts';
/// ```
use crate::source_placement_one_files_placement::{
    OneFilePlacementInput,
    placement_row_of_one_file,
};
/// Import the folder reading and the directory-name helper.
///
/// `dirname_of` names the folder a path stands in,
/// and `the_folder_the_file_stands_in` reads the folder a file immediately belongs to
/// together with the target folders the data gives it.
use crate::source_placement_reading_where_a_file_stands::{
    dirname_of,
    the_folder_the_file_stands_in,
};
/// Import the index placement reader and its answer shape.
///
/// `place_index_file` answers where one folder's own index goes,
/// and `IndexFilePlacement` is that answer as a placement,
/// a split,
/// a retired index or refusals.
use crate::source_placement_splitting_a_folders_index::{
    IndexFilePlacement,
    place_index_file,
};
/// Import the test of whether a file is its folder's index.
///
/// What:
///     `is_index` answers whether a module name is exactly `mod`,
///     the Rust name for a folder's index file;
///     its sibling a path ending check would also match a child folder's `mod`.
/// Why:
///     the two passes of the walk place non-index files first so each index reads their placements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isIndex } from './native-source-placement-the-names-of-a-file.ts';
/// ```
use crate::source_placement_the_names_of_a_file::is_index;
/// Import the helper that turns a row into a file's placement.
///
/// What:
///     `target_of` builds the placed file's path,
///     module path and shelf from its row and group record,
///     or the refusal sentence;
///     its sibling a bare path join would skip the shelf and module path.
/// Why:
///     a row answer must become the path and module path the file is written to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { targetOf } from './native-source-placement-the-path-a-placed-file-takes.ts';
/// ```
use crate::source_placement_the_path_a_placed_file_takes::target_of;
/// Import the placer for a file that takes its own module's rules.
///
/// What:
///     `place_by_its_own_module` builds the placement a file's own module rules name,
///     or the sentence refusing it;
///     its sibling `placement_row_of_one_file` answers only the row and leaves this step out.
/// Why:
///     a file no row places falls back on the rules of the module it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placeByItsOwnModule } from './native-source-placement-the-row-of-a-files-own-module.ts';
/// ```
use crate::source_placement_the_row_of_a_files_own_module::place_by_its_own_module;
/// Import sorted maps and sets for placements and targets.
use std::collections::BTreeMap;
/// Import the sorted set that lists each target folder once.
///
/// What:
///     `BTreeSet<String>` is a sorted set of owned strings in one balanced tree;
///     its siblings `HashSet` keep no order and `Vec` keeps duplicates.
/// Why:
///     the answer lists each target folder once,
///     in a fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const targets = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The inputs of placing every file of one source folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceSourceFilesInput = { programCrate: string; sourceFolder: string; data: PlacementData; decided: Map<string, PlacementRow>; folder: string; files: SourceFile[]; declarations: Map<string, string>; group: TheGroupOfEachTargetFolder };
/// ```
pub struct PlaceSourceFilesInput<'a> {
    /// The program crate's name.
    pub program_crate: &'a str,
    /// The source root's path under `src/`.
    pub source_folder: &'a str,
    /// The planning data.
    pub data: &'a PlacementData,
    /// Every decided row.
    pub decided: &'a BTreeMap<String, PlacementRow>,
    /// The folder the walk was handed.
    pub folder: &'a str,
    /// The files of that walk.
    pub files: &'a [SourceFile],
    /// The last declaring file of each `#[path]` name.
    pub declarations: &'a BTreeMap<String, String>,
    /// The group record naming each target folder's shelf.
    pub group: &'a TheGroupOfEachTargetFolder,
}

/// The target folders one folder's placed files go to,
/// sorted.
fn target_folders_of(placements: &[FilePlacement]) -> Vec<String> {
    // Each target folder once.
    let mut targets: BTreeSet<String> = BTreeSet::new();
    for placement in placements {
        targets.insert(placement.target_folder.clone());
    }
    return targets.into_iter().collect();
}

/// One file's placement or the sentence refusing it.
fn place_one(
    inputs: PlacementInputs<'_>,
    folder: &str,
    files: &[SourceFile],
    declarations: &BTreeMap<String, String>,
    file: &SourceFile,
    group: &TheGroupOfEachTargetFolder,
) -> Result<PlacementResult, PlacementDataError> {
    let answer: OneFilesPlacement = placement_row_of_one_file(
        &OneFilePlacementInput {
            inputs,
            folder,
            files,
            declarations,
            file,
            chain: None,
            own: None,
            place_the_subject: None,
        },
    )?;
    match answer {
        OneFilesPlacement::SplitsInto(into) => {
            return Ok(PlacementResult::Refused(format!(
                "'{}' is the index of a folder the data places into {} target folders ({}), so the file that follows it goes with no one of them: each target folder owes an index of its own, and the index's lines are split among them",
                file.path,
                into.len(),
                into.join(", ")
            )));
        }
        OneFilesPlacement::ByItsOwnRules => {
            let own = the_folder_the_file_stands_in(inputs.data, file, folder);
            return place_by_its_own_module(inputs, folder, files, file, &own);
        }
        OneFilesPlacement::Refusal(message) => {
            return Ok(PlacementResult::Refused(message));
        }
        OneFilesPlacement::Row(row_answer) => {
            let target = target_of(
                file,
                &row_answer.row,
                &row_answer.rule,
                group,
                inputs.program_crate,
                inputs.source_folder,
            );
            return match target {
                Ok(placement) => Ok(PlacementResult::Placed(placement)),
                Err(message) => Ok(PlacementResult::Refused(message)),
            };
        }
    }
}

/// Places every file of one source folder by the data and the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeSourceFiles(input: PlaceSourceFilesInput): PlacementAnswer
/// ```
pub fn place_source_files(
    input: &PlaceSourceFilesInput<'_>
) -> Result<PlacementAnswer, PlacementDataError> {
    // The shared inputs for the row rules.
    let inputs = PlacementInputs {
        data: input.data,
        decided: input.decided,
        group: Some(input.group),
        program_crate: input.program_crate,
        source_folder: input.source_folder,
    };
    // The placement of each file but the folder's own index.
    let mut placed: BTreeMap<String, PlacementResult> = BTreeMap::new();
    for file in input.files {
        if is_index(&file.module) {
            continue;
        }
        let result = place_one(
            inputs,
            input.folder,
            input.files,
            input.declarations,
            file,
            input.group,
        )?;
        placed.insert(file.path.clone(), result);
    }
    // Every placed non-index file, for the index to read their placement from.
    let mut placed_files: Vec<FilePlacement> = Vec::new();
    for result in placed.values() {
        if let PlacementResult::Placed(placement) = result {
            placed_files.push(placement.clone());
        }
    }
    // Every placed file and every file nothing places.
    let mut placements: Vec<FilePlacement> = Vec::new();
    let mut refused: Vec<RefusedFile> = Vec::new();
    // Each split index, reported folder, removed index and retired top doc.
    let mut split_indexes: Vec<SplitIndexPlacement> = Vec::new();
    let mut reported_target_folders: Vec<String> = Vec::new();
    let mut removed_indexes: Vec<String> = Vec::new();
    let mut retired_index_top_docs: Vec<RetiredIndexTopDoc> = Vec::new();
    for file in input.files {
        if !is_index(&file.module) {
            let one: &PlacementResult = match placed.get(&file.path) {
                Some(found) => found,
                None => continue,
            };
            match one {
                PlacementResult::Refused(message) => {
                    refused.push(RefusedFile {
                        source: file.path.clone(),
                        message: message.clone(),
                    });
                }
                PlacementResult::Placed(placement) => {
                    placements.push(placement.clone());
                }
            }
            continue;
        }
        // Where the folder's index goes.
        let answer: IndexFilePlacement = place_index_file(
            input.data,
            input.decided,
            input.folder,
            input.files,
            &placed_files,
            input.group,
            input.program_crate,
            input.source_folder,
            file,
        )?;
        match answer {
            IndexFilePlacement::Refusals(messages) => {
                for message in messages {
                    refused.push(RefusedFile {
                        source: file.path.clone(),
                        message,
                    });
                }
            }
            IndexFilePlacement::Retired {
                children,
            } => {
                removed_indexes.push(file.path.clone());
                retired_index_top_docs.push(RetiredIndexTopDoc {
                    source: file.path.clone(),
                    folder: dirname_of(&file.path),
                    children,
                    top_doc: the_top_doc_without_the_list(&file.text),
                });
            }
            IndexFilePlacement::Placement(placement) => {
                placements.push(placement);
            }
            IndexFilePlacement::Split {
                indexes,
                reported,
            } => {
                split_indexes.extend(indexes);
                reported_target_folders.extend(reported);
                removed_indexes.push(file.path.clone());
            }
        }
    }
    // The target folders the placed files go to.
    let target_folders: Vec<String> = target_folders_of(&placements);
    return Ok(PlacementAnswer {
        placements,
        refused,
        target_folders,
        split_indexes,
        removed_indexes,
        retired_index_top_docs,
        reported_target_folders,
    });
}
