//! What:
//!  The row the placement rules name for one file's own module.
//! Why:
//!  A row of the planning data places first,
//!  then the split rule,
//!  then the folder's one target,
//!  then a decided row,
//!  then the whole-folder target of an already moved file.
//!  A file no rule places is refused by a sentence naming it.
//!  Captured from `native-source-folder-placement-the-row-of-a-files-own-module.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { placeByItsOwnModule, rowByItsOwnModule } from './native-source-folder-placement-the-row-of-a-files-own-module.ts';
//! ```

/// Import placement records,
/// errors and inputs.
use crate::source_placement::{
    OneFilesPlacement,
    PlacementDataError,
    PlacementInputs,
    PlacementResult,
    PlacementRow,
    PlacementRowAnswer,
    SourceFile,
    TheFolderAFileStandsIn,
};
/// Import folder name splitting and path targeting.
use crate::source_placement_reading_the_planning_data::folder_named;
/// Import the two readings of where a file stands and which row places it.
///
/// What:
///     `decided_row_of` looks up the row a decided file plans,
///     and `the_whole_folder_the_file_stands_in` answers the row of a source folder the data places whole;
///     their sibling reading the data directly would miss a decided row at the file's level key.
/// Why:
///     the rules try a decided row before the whole-folder target of an already moved file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decidedRowOf, theWholeFolderTheFileStandsIn } from './native-source-folder-placement-reading-where-a-file-stands.ts';
/// ```
use crate::source_placement_reading_where_a_file_stands::{
    decided_row_of,
    the_whole_folder_the_file_stands_in,
};
/// Import the helper that turns a row into a placed file.
///
/// What:
///     `target_of` builds the placed file's path,
///     module path and shelf from its row and group record,
///     or the refusal sentence;
///     its sibling a bare path join would skip the shelf and module path.
/// Why:
///     the row the rules name becomes the file's placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { targetOf } from './native-source-placement-the-path-a-placed-file-takes.ts';
/// ```
use crate::source_placement_the_path_a_placed_file_takes::target_of;

/// The refusal sentence for a file nothing places.
fn refusal_sentence(source: &str) -> String {
    return format!(
        "'{source}' has no placement: no row of the planning data, no module of its folder whose name it begins, no one target for its folder, and no row in layout-placement/decided/"
    );
}

/// A row answer or the sentence refusing a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RowOrRefusal = PlacementRowAnswer | { refusal: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowOrRefusal {
    /// The row and its placing rule.
    Row(
        /// The row and the sentence naming the rule that gave it.
        PlacementRowAnswer,
    ),
    /// The refusal sentence.
    Refusal(
        /// The sentence naming the file and how no rule places it.
        String,
    ),
}

/// The placement a file's own module rules name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeByItsOwnModule({ data, decided, folder, files, file, group, programCrate, sourceFolder, own }: ...): FilePlacement | string
/// ```
pub fn place_by_its_own_module(
    inputs: PlacementInputs<'_>,
    folder: &str,
    files: &[SourceFile],
    file: &SourceFile,
    own: &TheFolderAFileStandsIn,
) -> Result<PlacementResult, PlacementDataError> {
    // The row the rules of the file's own module name, or the refusal.
    let answer = row_by_its_own_module(inputs, folder, files, file, own)?;
    match answer {
        RowOrRefusal::Refusal(message) => return Ok(PlacementResult::Refused(message)),
        RowOrRefusal::Row(row_answer) => {
            let group = match inputs.group {
                Some(found) => found,
                None => {
                    return Err(PlacementDataError::new(
                        "the group record is required to place a file by its own module",
                    ));
                }
            };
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

/// The row the rules of one file's own module name,
/// or the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rowByItsOwnModule({ data, decided, folder, files, file, group, programCrate, sourceFolder, own }: ...): RowOrRefusal
/// ```
pub fn row_by_its_own_module(
    inputs: PlacementInputs<'_>,
    folder: &str,
    files: &[SourceFile],
    file: &SourceFile,
    own: &TheFolderAFileStandsIn,
) -> Result<RowOrRefusal, PlacementDataError> {
    // The one target the folder the file stands in has, when it has one.
    let one_target = if own.targets.len() == 1 {
        own.targets.first()
    } else {
        None
    };
    // The planning data's row for this module.
    if let Some(row) = inputs.data.placements.get(&file.module) {
        return Ok(RowOrRefusal::Row(PlacementRowAnswer {
            row: row.clone(),
            rule: "the planning data's row for this module".to_string(),
        }));
    }
    // The longest placed module of this folder whose name this module begins.
    let mut candidates: Vec<&SourceFile> = Vec::new();
    for candidate in files {
        let begins: bool = file.module.starts_with(&format!("{}_", candidate.module));
        if candidate.module != file.module
            && !candidate.sidecar
            && begins
            && inputs.data.placements.contains_key(&candidate.module)
        {
            candidates.push(candidate);
        }
    }
    candidates.sort_by(|left, right| return right.module.len().cmp(&left.module.len()));
    if let Some(split) = candidates.first()
        && let Some(placed) = inputs.data.placements.get(&split.module)
    {
        return Ok(RowOrRefusal::Row(PlacementRowAnswer {
            row: PlacementRow {
                crate_name: placed.crate_name.clone(),
                folder: placed.folder.clone(),
                file: file.module.clone(),
            },
            rule: format!("the split rule, which joins {}'s row", split.module),
        }));
    }
    if let Some(target) = one_target {
        let (crate_name, target_folder) = folder_named(&target.target)?;
        return Ok(RowOrRefusal::Row(PlacementRowAnswer {
            row: PlacementRow {
                crate_name,
                folder: target_folder,
                file: file.module.clone(),
            },
            rule: format!("the one target of its source folder {}", own.folder),
        }));
    }
    // The decided row written for this file, read by key and target.
    let decided_row = decided_row_of(
        file,
        inputs.decided,
        inputs.data,
        inputs.group,
        inputs.program_crate,
        inputs.source_folder,
    );
    if let Some(found) = decided_row {
        // The rule sentence naming whether the row was found by key.
        let rule: String = if found.by_key {
            format!(
                "the decided row in layout-placement/decided/{}.json",
                folder.replace('/', "__")
            )
        } else {
            "the decided row of another folder, which sends this file here already".to_string()
        };
        return Ok(RowOrRefusal::Row(PlacementRowAnswer {
            row: found.row,
            rule,
        }));
    }
    // The row of a source folder the data places whole into the folder the file stands in.
    let whole = the_whole_folder_the_file_stands_in(
        inputs.data,
        inputs.group,
        &own.folder,
        inputs.source_folder,
    );
    if let Some((crate_name, folder_name)) = whole {
        return Ok(RowOrRefusal::Row(PlacementRowAnswer {
            row: PlacementRow {
                crate_name,
                folder: folder_name,
                file: file.module.clone(),
            },
            rule: format!(
                "the one target of the folder the move already wrote, {}",
                own.folder
            ),
        }));
    }
    return Ok(RowOrRefusal::Refusal(refusal_sentence(&file.path)));
}

/// Turn a row-or-refusal answer into a one-file placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function asOneFilesPlacement(answer: RowOrRefusal): OneFilesPlacement
/// ```
pub fn as_one_files_placement(answer: RowOrRefusal) -> OneFilesPlacement {
    return match answer {
        RowOrRefusal::Row(row_answer) => OneFilesPlacement::Row(row_answer),
        RowOrRefusal::Refusal(message) => OneFilesPlacement::Refusal(message),
    };
}
