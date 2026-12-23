//! What:
//!  Where the mover places one file:
//!  a row,
//!  a split,
//!  a refusal or its own module rules.
//! Why:
//!  The rules follow the placement guide's order and answer the one reading every caller uses.
//!  A folder's index goes to its one target or splits,
//!  a test target root takes its decided row,
//!  a sidecar follows its subject,
//!  and any other file takes its own module's rules.
//!  Captured from `native-source-placement-one-files-placement.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { placementRowOfOneFile } from './native-source-folder-placement-one-files-placement.ts';
//! ```

/// Import placement records,
/// errors and callback types.
use crate::source_placement::{
    FolderTarget,
    OneFilesPlacement,
    PlacementDataError,
    PlacementInputs,
    PlacementRowAnswer,
    SourceFile,
    TheCallersOrderForASubject,
    TheFolderAFileStandsIn,
    TheSubjectFilesRow,
};
/// Import the subject-sidecar row reader.
use crate::source_placement_the_row_of_a_sidecar::the_row_of_a_sidecar;
/// Import the own-module row reader.
use crate::source_placement_the_row_of_a_files_own_module::{
    as_one_files_placement,
    row_by_its_own_module,
};
/// Import the folder reader,
/// index target choice and decided row reader.
use crate::source_placement_reading_where_a_file_stands::{
    decided_row_of,
    the_folder_the_file_stands_in,
};
/// Import the test of whether a file is its folder's index.
///
/// What:
///     `is_index` answers whether a module name is exactly `mod`,
///     the Rust name for a folder's index file;
///     its sibling a path ending check would also match `mod.rs` of a child folder.
/// Why:
///     an index file takes a rule of its own:
///     one target row or a split per target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isIndex } from './native-source-placement-the-names-of-a-file.ts';
/// ```
use crate::source_placement_the_names_of_a_file::is_index;
/// Import the reader that chooses an index file's target folder.
///
/// What:
///     `index_target_of` answers whether a folder's index goes to one target
///     (from the folder's row or from its files' rows) or splits;
///     its sibling reading one placement row would miss the several targets an index splits into.
/// Why:
///     a folder's index may have to split into one index per target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { indexTargetOf } from './native-source-placement-the-target-folders-of-an-index.ts';
/// ```
use crate::source_placement_the_target_folders_of_an_index::index_target_of;
/// Import sorted collections for declarations and the chain.
use std::collections::BTreeMap;
/// Import the sorted set that names the sidecars a chain of subjects visited.
///
/// What:
///     `BTreeSet<String>` is a sorted set of owned strings in one balanced tree;
///     its siblings `HashSet` keep no order and `Vec` keeps duplicates.
/// Why:
///     a sidecar's chain is looked up by name and kept in a fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chain = new Set<string>();
/// ```
use std::collections::BTreeSet;

/// The inputs of placing one file through the placement rules.
pub struct OneFilePlacementInput<'a> {
    /// The shared data,
    /// decided rows,
    /// group and crate names.
    pub inputs: PlacementInputs<'a>,
    /// The folder the walk was handed.
    pub folder: &'a str,
    /// The files of that walk.
    pub files: &'a [SourceFile],
    /// The declaring file of every `#[path]` name.
    pub declarations: &'a BTreeMap<String, String>,
    /// The file to place.
    pub file: &'a SourceFile,
    /// The sidecars a chain of subjects has followed.
    pub chain: Option<&'a BTreeSet<String>>,
    /// The folder the file stands in,
    /// when already read.
    pub own: Option<&'a TheFolderAFileStandsIn>,
    /// A caller's own order for a sidecar's subject.
    pub place_the_subject: Option<&'a TheCallersOrderForASubject<'a>>,
}

/// The words saying how many targets a folder has,
/// for a refusal that names the count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderTargetsSentence({ folderTargets }: { folderTargets: FolderTarget[] }): string
/// ```
pub fn folder_targets_sentence(folder_targets: &[FolderTarget]) -> String {
    if folder_targets.is_empty() {
        return "no target".to_string();
    }
    // The target names joined with commas.
    let mut names: Vec<String> = Vec::new();
    for target in folder_targets {
        names.push(target.target.clone());
    }
    return format!("several targets ({})", names.join(", "));
}

/// Where the mover places one file,
/// as its row,
/// split,
/// refusal or own rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placementRowOfOneFile(input: OneFilePlacementInput): OneFilesPlacement
/// ```
pub fn placement_row_of_one_file(
    input: &OneFilePlacementInput<'_>
) -> Result<OneFilesPlacement, PlacementDataError> {
    let inputs = input.inputs;
    // The folder the file immediately stands in and the targets the data gives it.
    let standing_here: TheFolderAFileStandsIn = match input.own {
        Some(found) => found.clone(),
        None => the_folder_the_file_stands_in(inputs.data, input.file, input.folder),
    };
    if is_index(&input.file.module) {
        // The folder's own target, or the several target folders its index splits into.
        let index = index_target_of(
            inputs.data,
            inputs.decided,
            input.files,
            &standing_here.folder,
            &standing_here.targets,
            &input.file.text,
        )?;
        if index.found {
            // The rule sentence naming where the one target came from.
            let rule: String = if index.from_the_row {
                format!("its source folder's one target {}", standing_here.folder)
            } else {
                "the one target folder its own rows name".to_string()
            };
            return Ok(OneFilesPlacement::Row(PlacementRowAnswer {
                row: crate::source_placement::PlacementRow {
                    crate_name: index.crate_name,
                    folder: index.folder,
                    file: input.file.module.clone(),
                },
                rule,
            }));
        }
        if index.rows.len() > 1 {
            return Ok(OneFilesPlacement::SplitsInto(index.rows));
        }
        return Ok(OneFilesPlacement::Refusal(format!(
            "'{}' is the index of a folder the data gives {}, so the tool cannot tell which target folder's index it becomes",
            input.file.path,
            folder_targets_sentence(&index.every_target)
        )));
    }
    if input.file.test_target {
        // The decided row that plans a test target's root.
        let decided_row = decided_row_of(
            input.file,
            inputs.decided,
            inputs.data,
            inputs.group,
            inputs.program_crate,
            inputs.source_folder,
        );
        return match decided_row {
            None => Ok(OneFilesPlacement::Refusal(format!(
                "'{}' is the root of a test target the crate's manifest names, and it is no sidecar: no subject places it, and no row in layout-placement/decided/ plans it",
                input.file.path
            ))),
            Some(found) => Ok(OneFilesPlacement::Row(PlacementRowAnswer {
                row: found.row,
                rule: "its own decided row in layout-placement/decided/, which plans a test target's root".to_string(),
            })),
        };
    }
    if input.file.sidecar {
        // The reading of one subject file's row handed to the sidecar reader.
        let place_the_file_impl = |file: &SourceFile,
                                   own: Option<&TheFolderAFileStandsIn>,
                                   chain: Option<&BTreeSet<String>>|
         -> Result<OneFilesPlacement, PlacementDataError> {
            return placement_row_of_one_file(&OneFilePlacementInput {
                inputs,
                folder: input.folder,
                files: input.files,
                declarations: input.declarations,
                file,
                chain,
                own,
                place_the_subject: None,
            });
        };
        let place_the_file: &TheSubjectFilesRow<'_> = &place_the_file_impl;
        return the_row_of_a_sidecar(
            inputs,
            input.folder,
            input.files,
            input.declarations,
            input.file,
            &standing_here,
            input.chain,
            input.place_the_subject,
            place_the_file,
        );
    }
    let row = row_by_its_own_module(
        inputs,
        input.folder,
        input.files,
        input.file,
        &standing_here,
    )?;
    return Ok(as_one_files_placement(row));
}
