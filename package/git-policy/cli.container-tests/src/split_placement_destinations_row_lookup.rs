//! What:
//!  The order a file's placement is found in:
//!  a planning row,
//!  a row whose file already stands there,
//!  the split rule,
//!  a source folder's one target,
//!  and a decided row.
//! Why:
//!  One reading serves every file so no caller carries a copy of the order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placement-rules.ts
//! ```

/// Import the current placement data and standing path key helper.
use crate::crate_loop_placement_data::{PlacementData, key_of_standing_path};
/// Import the placement row record.
use crate::crate_loop_reading_steps::PlacementRow;
/// Import shared path helpers.
use crate::crate_loop_placement_rows_helpers::{folder_of, module_of, place_file_of};
/// Import the placement index and its split and target rules.
use crate::split_placement_destinations_placement_index::{
    PlacementIndex,
    one_target_of,
    split_from,
};
/// Import target folder key helpers.
use crate::split_placement_destinations_target_folder_rules::standing_key;

/// The place a file's own path gives in a row's two destination segments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePlace {
    /// The folder the file stands in.
    pub folder: String,
    /// The file's own name without its Rust ending.
    pub file: String,
}

/// The rule of the plan's data a file's placement came from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowRule {
    /// The planning row keyed by the module's own name.
    PlanningRowOfItsModule,
    /// The planning row whose destination is where the file already stands.
    PlanningRowWhoseFileStandsWhereThisOneStands,
    /// The split rule joining a placed module.
    SplitRule {
        /// The placed module the file's name splits from.
        joins: String,
    },
    /// The one target of the file's source folder.
    OneTargetOfItsSourceFolder,
    /// The decided row keyed by the file's path under the data's level.
    DecidedRowAtItsPath,
    /// The decided row whose destination is where the file already stands.
    DecidedRowWhoseFileStandsWhereThisOneStands,
    /// The one target of the folder the move already wrote.
    OneTargetOfTheFolderTheMoveAlreadyWrote,
}

/// The method that prints one row rule's sentence.
impl RowRule {
    /// The rule sentence a report prints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ruleText(rowRule);
    /// ```
    pub fn text(&self) -> String {
        return match self {
            Self::PlanningRowOfItsModule => {
                "the planning row of its module".to_string()
            }
            Self::PlanningRowWhoseFileStandsWhereThisOneStands => {
                "the planning row whose file stands where this one stands".to_string()
            }
            Self::SplitRule { joins } => {
                format!("the split rule, joining {joins}")
            }
            Self::OneTargetOfItsSourceFolder => {
                "the one target of its source folder".to_string()
            }
            Self::DecidedRowAtItsPath => {
                "the decided row at its path".to_string()
            }
            Self::DecidedRowWhoseFileStandsWhereThisOneStands => {
                "the decided row whose file stands where this one stands".to_string()
            }
            Self::OneTargetOfTheFolderTheMoveAlreadyWrote => {
                "the one target of the folder the move already wrote, where the file stands"
                    .to_string()
            }
        };
    }
}

/// One file's placed row and the rule that chose it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRowPlacement {
    /// The row that places the file.
    pub row: PlacementRow,
    /// The rule that chose the row.
    pub rule: RowRule,
}

/// The place a file's own path gives,
/// in the two segments a row's destination is written as.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placeOf({ pathUnderSource });
/// ```
pub fn place_of(path_under_source: &str) -> FilePlace {
    let file: String = place_file_of(path_under_source);
    let folder: String = folder_of(path_under_source);
    return FilePlace {
        folder,
        file,
    };
}

/// Read one file's placement in the placement guide's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placementIn({ data, index, pathUnderSource, standing });
/// ```
pub fn placement_in(
    data: &PlacementData,
    index: &PlacementIndex,
    path_under_source: &str,
    standing: Option<&[String]>,
) -> Option<FileRowPlacement> {
    let module: String = module_of(path_under_source);
    let folder: String = folder_of(path_under_source);
    let place: FilePlace = place_of(path_under_source);
    if let Some(planned) = data.placements.get(&module) {
        return Some(FileRowPlacement {
            row: planned.clone(),
            rule: RowRule::PlanningRowOfItsModule,
        });
    }
    let place_key: String = standing_key(&place.folder, &place.file);
    if let Some(planned_here) = index.planned_at.get(&place_key) {
        return Some(FileRowPlacement {
            row: planned_here.clone(),
            rule: RowRule::PlanningRowWhoseFileStandsWhereThisOneStands,
        });
    }
    if let Some(split) = split_from(data, index, &module, &folder, standing) {
        return Some(FileRowPlacement {
            row: PlacementRow {
                crate_name: split.row.crate_name,
                folder: split.row.folder,
                file: module,
            },
            rule: RowRule::SplitRule {
                joins: split.name,
            },
        });
    }
    if let Some(target) = one_target_of(data, &folder, &index.level) {
        return Some(FileRowPlacement {
            row: PlacementRow {
                crate_name: target.crate_name,
                folder: target.folder,
                file: module,
            },
            rule: RowRule::OneTargetOfItsSourceFolder,
        });
    }
    let decided_key: String = key_of_standing_path(path_under_source, &index.level);
    if let Some(decided) = data.decided.get(&decided_key) {
        return Some(FileRowPlacement {
            row: decided.clone(),
            rule: RowRule::DecidedRowAtItsPath,
        });
    }
    if let Some(decided_here) = index.decided_at.get(&place_key) {
        return Some(FileRowPlacement {
            row: decided_here.clone(),
            rule: RowRule::DecidedRowWhoseFileStandsWhereThisOneStands,
        });
    }
    if let Some(whole) = index.whole_folder_at.get(&place.folder) {
        return Some(FileRowPlacement {
            row: PlacementRow {
                crate_name: whole.crate_name.clone(),
                folder: whole.folder.clone(),
                file: module,
            },
            rule: RowRule::OneTargetOfTheFolderTheMoveAlreadyWrote,
        });
    }
    return None;
}
