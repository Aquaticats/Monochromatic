//! What:
//!  The mover's one rule for a file that is no planning row's own,
//!  and the old index split check over the folder's files below it.
//! Why:
//!  A sidecar follows its subject and an old index goes to its one target or splits,
//!  and the mover already owns that single rule;
//!  this module feeds it the prepared tree and folder file facts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placementRowOfOneFile and isSplitIntoOtherFolders in the-crate-split-rounds-left-placements-one-files-place.ts
//! ```

/// Import the current placement data,
/// row and index records.
use crate::crate_loop_placement_data::PlacementData as LoopPlacementData;
/// Import the row shape the current loop's decided map holds.
///
/// What:
///     `PlacementRow` is one placement row:
///     crate,
///     target folder and new file name;
///     its sibling `source_placement::PlacementRow` is the same shape under the mover's own type.
/// Why:
///     the current loop's decided rows are converted to the mover's row before the rule runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlacementRow } from './crate-loop-reading-steps.ts';
/// ```
use crate::crate_loop_reading_steps::PlacementRow;
/// Import the mover records,
/// row answer and one file rule.
use crate::source_placement::{
    OneFilesPlacement,
    PlacementInputs,
    PlacementRow as SourcePlacementRow,
    PlacementRowAnswer,
    SourceFile,
    TheCallersOrderForASubject,
};
/// Import the mover's single per-file placement rule and its input record.
///
/// What:
///     `OneFilePlacementInput` is the record of one file's walk inputs,
///     and `placement_row_of_one_file` answers its row,
///     split,
///     refusal or own rules;
///     its sibling writing that rule again here would drift from the mover.
/// Why:
///     a sidecar or an index file takes the one rule the mover already owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placementRowOfOneFile, type OneFilePlacementInput } from './native-source-placement-one-files-placement.ts';
/// ```
use crate::source_placement_one_files_placement::{
    OneFilePlacementInput,
    placement_row_of_one_file,
};
/// Import the reader that keeps the last declaring file of each `#[path]` name.
///
/// What:
///     `the_last_declarer_of_each_name` answers each declared name's declaring file,
///     keeping the last in walk order;
///     its sibling a map of the first declarer would name a file the crate does not use.
/// Why:
///     the mover's declarations map is keyed by name and holds one file per name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theLastDeclarerOfEachName } from './native-source-folder-placement-reading-the-source-tree.ts';
/// ```
use crate::source_placement_reading_the_source_tree::the_last_declarer_of_each_name;
/// Import the reader of the targets the data gives one source folder.
///
/// What:
///     `source_folder_targets_of` reads a folder's targets at its path
///     and at the level key the data spells;
///     its sibling a path-only lookup would miss a folder keyed at the data's level.
/// Why:
///     a folder whose data names several targets sends its index to the split rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sourceFolderTargetsOf } from './native-source-folder-placement-reading-where-a-file-stands.ts';
/// ```
use crate::source_placement_reading_where_a_file_stands::source_folder_targets_of;
/// Import the two file-name predicates used here.
///
/// What:
///     `module_of_file` is the module name a file's own path gives it,
///     and `is_sidecar` tells a `_tests.rs` file;
///     their sibling a path comparison would miss a sidecar's subject file.
/// Why:
///     the rule builds the file's module name and its sidecar flag from the path under `src`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isSidecar, moduleOfFile } from './native-source-placement-the-names-of-a-file.ts';
/// ```
use crate::source_placement_the_names_of_a_file::{
    is_sidecar,
    module_of_file,
};
/// Import the reader of the target folders one index goes into.
///
/// What:
///     `index_target_folders_of` lists every `crate/folder` a folder's own index goes into,
///     sorted;
///     its sibling reading one target row would miss the several targets a split index owes.
/// Why:
///     an old index whose files land in several target folders splits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { indexTargetFoldersOf } from './native-source-placement-the-target-folders-of-an-index.ts';
/// ```
use crate::source_placement_the_target_folders_of_an_index::index_target_folders_of;
/// Import the placement order and index.
use crate::split_placement_destinations::{
    PlacementIndex,
    placement_in,
};
/// Import the placement records this rule reads.
use crate::split_file_placement_types::{
    PlacementError,
    PlacementFolderFiles,
};
/// Import the tree facts and the mover's data record.
///
/// What:
///     `PlacementTree` holds the modules standing in each folder,
///     the subjects,
///     paths,
///     sources and declarers of the tree,
///     and `TheMoversReading` the plan's data the mover's rule reads;
///     their sibling the raw files would make each reader walk the tree again.
/// Why:
///     the one-file rule is asked with the already-read tree and the mover's reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlacementTree, TheMoversReading } from './split-rust-source-paths-placement-facts.ts';
/// ```
use crate::split_rust_source_paths::{
    PlacementTree,
    TheMoversReading,
};
/// Import the source path helpers.
use crate::split_rust_source_paths_paths::folder_of;
/// Import ordered maps and paths.
use std::collections::BTreeMap;
/// Import the owned path buffer the file's path on disk is joined into.
///
/// What:
///     `PathBuf` is an owned,
///     growable filesystem path,
///     and `Path` is its borrowed sibling;
///     `source_root.join` needs an owned buffer to hold the joined path.
/// Why:
///     the file's path on disk is joined to the source root before its text is looked up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathOnDisk: string = path.join(sourceRoot, pathUnderSource);
/// ```
use std::path::PathBuf;

/// The mover's own answer for one file that is no row's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placementRowOfOneFile({ data: mover.data, decided: mover.decided, folder, files, declarations, file, group: mover.group, programCrate, sourceFolder, placeTheSubject });
/// ```
pub(crate) fn placement_of_one_file(
    loop_data: &LoopPlacementData,
    index: &PlacementIndex,
    path_under_source: &str,
    folder: &str,
    named_by_manifest: bool,
    facts: &PlacementTree,
    mover: &TheMoversReading,
    files: &PlacementFolderFiles,
) -> Result<OneFilesPlacement, PlacementError> {
    // The file's module name without its Rust ending.
    let module: String = module_of_file(path_under_source);
    // The file's whole text, read from the path the tree keys its texts by.
    let path_on_disk: PathBuf = facts.source_root.join(path_under_source);
    let path_text: String = path_on_disk.to_string_lossy().into_owned();
    let text: String = match facts.sources.texts.get(path_text.as_str()) {
        Some(found) => found.clone(),
        None => String::new(),
    };
    // The files whose `#[path]` lines name this file.
    let declared_by: Vec<String> = match facts
        .declarers
        .get(format!("{module}.rs").as_str())
    {
        Some(found) => found.clone(),
        None => Vec::new(),
    };
    // The file as the mover's one rule reads it.
    let file = SourceFile {
        path: path_under_source.to_string(),
        module,
        text,
        sidecar: is_sidecar(path_under_source),
        test_target: named_by_manifest,
        declared_by,
    };
    // The declaring file of every `#[path]` name.
    let declarations: BTreeMap<String, String> =
        the_last_declarer_of_each_name(&facts.declarers);
    // The folder's own files, which a sidecar's subject is found in.
    let folder_files: &[SourceFile] = match files.own.get(folder) {
        Some(found) => found.as_slice(),
        None => &[],
    };
    // The mover's data, decided rows, group and two names.
    let inputs = PlacementInputs {
        data: &mover.data,
        decided: &mover.decided,
        group: mover.group.as_ref(),
        program_crate: &mover.program_crate,
        source_folder: &mover.source_folder,
    };
    // The caller's order for a sidecar's subject: the rules of its own
    // module, over this same placement reading.
    let place_the_subject = |subject: &SourceFile| -> Option<PlacementRowAnswer> {
        let subject_folder: String = folder_of(subject.path.as_str());
        let standing_for_subject: Option<Vec<String>> = facts
            .standing
            .get(&subject_folder)
            .cloned();
        let standing_slice: Option<&[String]> = standing_for_subject.as_deref();
        return match placement_in(
            loop_data,
            index,
            subject.path.as_str(),
            standing_slice,
        ) {
            Some(found) => Some(PlacementRowAnswer {
                row: source_row_of(found.row),
                rule: "the rules of its own module".to_string(),
            }),
            None => None,
        };
    };
    let place_the_subject_ref: &TheCallersOrderForASubject<'_> =
        &place_the_subject;
    return placement_row_of_one_file(&OneFilePlacementInput {
        inputs,
        folder,
        files: folder_files,
        declarations: &declarations,
        file: &file,
        chain: None,
        own: None,
        place_the_subject: Some(place_the_subject_ref),
    })
    .map_err(PlacementError::from);
}

/// Whether one old index file's own files land in more than one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// isSplitIntoOtherFolders({ pathUnderSource });
/// ```
pub(crate) fn is_split_into_other_folders(
    path_under_source: &str,
    mover: Option<&TheMoversReading>,
    facts: Option<&PlacementTree>,
    files: Option<&PlacementFolderFiles>,
) -> bool {
    if !crate::split_rust_source_paths_paths::is_old_index_file(
        path_under_source,
    ) {
        return false;
    }
    let (mover_reading, tree_facts, folder_file_maps) =
        match (mover, facts, files) {
            (Some(found_mover), Some(found_facts), Some(found_files)) => {
                (found_mover, found_facts, found_files)
            }
            _ => return false,
        };
    // The folder the index stands in.
    let folder: String = folder_of(path_under_source);
    // The index's whole text, read from the path the tree keys it by.
    let path_on_disk: PathBuf = tree_facts.source_root.join(path_under_source);
    let path_text: String = path_on_disk.to_string_lossy().into_owned();
    let text: String = match tree_facts.sources.texts.get(path_text.as_str()) {
        Some(found) => found.clone(),
        None => String::new(),
    };
    // The files the move's walk of the folder reads.
    let files_below: &[SourceFile] = match folder_file_maps.below.get(&folder) {
        Some(found) => found.as_slice(),
        None => &[],
    };
    // The targets the data's folder row gives the folder.
    let folder_targets = source_folder_targets_of(&mover_reading.data, &folder);
    // Every target folder the index's own files land in.
    let folders: Vec<String> = index_target_folders_of(
        &mover_reading.data,
        &mover_reading.decided,
        files_below,
        folder.as_str(),
        text.as_str(),
        &folder_targets,
    );
    return folders.len() != 1;
}

/// Convert the shared crate-split row into the mover's placement row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row;
/// ```
fn source_row_of(row: PlacementRow) -> SourcePlacementRow {
    return SourcePlacementRow {
        crate_name: row.crate_name,
        folder: row.folder,
        file: row.file,
    };
}
