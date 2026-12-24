//! What:
//!  The placement index and the split and one-target folder rules that answer a file placement.
//! Why:
//!  The rows of the plan's data are read once into ordered maps so one file's
//!  placement is a lookup rather than a walk of every row.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placement-rules-the-placement-index.ts
//! ```

/// Import the current placement data and standing path key helper.
use crate::crate_loop_placement_data::{
    PlacementData,
    key_of_standing_path,
};
/// Import shared row holding and target folder key helpers.
use crate::crate_loop_placement_rows_helpers::hold_row;
/// Import the placement row record.
use crate::crate_loop_reading_steps::PlacementRow;
/// Import the three readers of a target folder's name,
/// key and whole-folder row.
///
/// What:
///     `folder_name_of` names the target folder a row writes,
///     `standing_key` spells the key the data stores a folder under,
///     and `whole_folder_at_of` answers the row of a folder the data places whole;
///     their sibling reading these again here would drift from the destination rules.
/// Why:
///     the index holds each row under the key the data reads it back by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { folderNameOf, standingKey, wholeFolderAtOf } from './split-placement-destinations-target-folder-rules.ts';
/// ```
use crate::split_placement_destinations_target_folder_rules::{
    folder_name_of,
    standing_key,
    whole_folder_at_of,
};
/// Import ordered maps and sets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// The rows of the plan's data read one way each file can stand at them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementIndex {
    /// Each planning row whose file stands in a folder under a file name,
    /// keyed by `<folder>/<file>`.
    pub planned_at: BTreeMap<String, PlacementRow>,
    /// Each decided row whose file stands in a folder under a file name,
    /// keyed by `<folder>/<file>`.
    pub decided_at: BTreeMap<String, PlacementRow>,
    /// Each planning row's key by the own name of the target folder it names.
    pub planned_in_folder: BTreeMap<String, Vec<String>>,
    /// The row of each whole source folder keyed by its target path.
    pub whole_folder_at: BTreeMap<String, PlacementRow>,
    /// The level every path key of the data carries,
    /// or the empty text when the data carries none.
    pub level: String,
}

/// The rows of the plan's data read once into the index every file lookup uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placementIndexIn(data);
/// ```
pub fn placement_index_in(data: &PlacementData) -> PlacementIndex {
    let mut doubled: BTreeSet<String> = BTreeSet::new();
    let mut planned_at: BTreeMap<String, PlacementRow> = BTreeMap::new();
    let mut planned_in_folder: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (key, row) in &data.placements {
        let at: String = standing_key(&row.folder, &row.file);
        hold_row(&mut planned_at, &mut doubled, at, row);
        let folder_name: String = folder_name_of(&row.folder);
        let keys = planned_in_folder.entry(folder_name).or_default();
        keys.push(key.clone());
    }
    let mut decided_at: BTreeMap<String, PlacementRow> = BTreeMap::new();
    for row in data.decided.values() {
        let at: String = standing_key(&row.folder, &row.file);
        hold_row(&mut decided_at, &mut doubled, at, row);
    }
    let whole_folder_at: BTreeMap<String, PlacementRow> = whole_folder_at_of(data);
    let level: String = data.level.clone();
    return PlacementIndex {
        planned_at,
        decided_at,
        planned_in_folder,
        whole_folder_at,
        level,
    };
}

/// The placed module a file splits from,
/// with the row of that module.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SplitFrom {
    /// The placed module name the new module joins.
    pub name: String,
    /// The row of that placed module.
    pub row: PlacementRow,
}

/// The placed module one module splits from:
/// the longest placed name that starts the new module and ends on an underscore.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// splitFrom({ data, index, module, folder, standing });
/// ```
pub fn split_from(
    data: &PlacementData,
    index: &PlacementIndex,
    module: &str,
    folder: &str,
    standing: Option<&[String]>,
) -> Option<SplitFrom> {
    let names: Vec<String> = match standing {
        None => data.placements.keys().cloned().collect(),
        Some(standing_modules) => {
            let mut all: Vec<String> = standing_modules.to_vec();
            let folder_name: String = folder_name_of(folder);
            if let Some(placed) = index.planned_in_folder.get(&folder_name) {
                all.extend(placed.iter().cloned());
            }
            all
        }
    };
    let mut longest: String = String::new();
    for placed in names {
        if placed.len() >= module.len() {
            continue;
        }
        if !module.starts_with(&format!("{placed}_")) {
            continue;
        }
        if !data.placements.contains_key(&placed) {
            continue;
        }
        if placed.len() > longest.len() {
            longest = placed;
        }
    }
    if longest.is_empty() {
        return None;
    }
    let row: &PlacementRow = data.placements.get(&longest)?;
    return Some(SplitFrom {
        name: longest,
        row: row.clone(),
    });
}

/// The one target of a source folder,
/// when every target that folder holds names one crate and one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// oneTargetOf({ data, folder, level });
/// ```
pub fn one_target_of(
    data: &PlacementData,
    folder: &str,
    level: &str,
) -> Option<PlacementRow> {
    let key: String = key_of_standing_path(folder, level);
    let targets: &Vec<String> = data.folder_targets.get(&key)?;
    if targets.is_empty() {
        return None;
    }
    let mut crates: BTreeSet<String> = BTreeSet::new();
    let mut folders: BTreeSet<String> = BTreeSet::new();
    for target in targets {
        let mut pieces = target.split('/');
        let crate_name: &str = pieces.next()?;
        let into: &str = pieces.next().unwrap_or("");
        let _ = crates.insert(crate_name.to_string());
        let _ = folders.insert(into.to_string());
    }
    if crates.len() != 1 || folders.len() != 1 {
        return None;
    }
    let crate_name: String = crates.into_iter().next()?;
    let into: String = folders.into_iter().next()?;
    return Some(PlacementRow {
        crate_name,
        folder: into,
        file: String::new(),
    });
}
