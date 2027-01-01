//! What:
//!  The faults of the plan's placement data that no single file placement can answer:
//!  rows whose file stands at neither end,
//!  and places two rows name.
//! Why:
//!  A stale row and a doubled destination leave the data itself to mend,
//!  so a reading names them rather than guessing which row placed a file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placement-faults.ts
//! ```

/// Import the current placement data.
use crate::crate_loop_placement_data::PlacementData;
/// Import shared path helpers and standing keys.
use crate::crate_loop_placement_rows_helpers::{
    folder_of,
    module_of,
    place_file_of,
};
/// Import the shape one placement row is read in.
///
/// What:
///     `PlacementRow` is one placement row:
///     crate,
///     target folder and new file name;
///     its sibling `source_placement::PlacementRow` is the mover's own type of the same shape.
/// Why:
///     the fault reader names the row its key and destination belong to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlacementRow } from './crate-loop-reading-steps.ts';
/// ```
use crate::crate_loop_reading_steps::PlacementRow;
/// Import the helper that spells a folder's standing path key.
///
/// What:
///     `standing_key` builds the data key a folder or file is stored under at the data's level;
///     its sibling writing the folder path alone would miss a level-prefixed key.
/// Why:
///     a stale row is found by asking whether its old or new path key is in the data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { standingKey } from './split-placement-destinations-target-folder-rules.ts';
/// ```
use crate::split_placement_destinations_target_folder_rules::standing_key;
/// Import ordered collections.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// Which of the data's two maps holds a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    /// A planning row keyed by module name.
    Planning,
    /// A decided row keyed by source path.
    Decided,
}

/// The method that prints the word the TypeScript record writes for a kind.
impl RowKind {
    /// The word the TypeScript record writes for this kind.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rowKind === 'planning' ? 'planning' : 'decided';
    /// ```
    pub fn text(&self) -> &'static str {
        return match self {
            Self::Planning => "planning",
            Self::Decided => "decided",
        };
    }
}

/// One row whose file stands at neither end.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowAtNeitherEnd {
    /// Which of the data's two maps holds the row.
    pub kind: RowKind,
    /// The row's own key,
    /// which is its old end.
    pub key: String,
    /// Where the row sends a file,
    /// which is its new end.
    pub row: PlacementRow,
}

/// Two or more rows of the data that send a file to one place.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaceTwoRowsName {
    /// The place the rows name,
    /// written `<folder>/<file>`.
    pub place: String,
    /// The key of each row that names it,
    /// in the order the data holds them.
    pub rows: Vec<String>,
}

/// What the fault reading found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlacementFaults {
    /// The rows whose file stands at neither end,
    /// in the order the data holds them.
    pub rows_at_neither_end: Vec<RowAtNeitherEnd>,
    /// The places two or more rows name,
    /// in place order.
    pub places_two_rows_name: Vec<PlaceTwoRowsName>,
}

/// Every old end the tree holds.
struct PlacementEnds {
    /// The module names the tree's files declare.
    modules: BTreeSet<String>,
    /// The paths the tree holds under `src`.
    paths: BTreeSet<String>,
    /// The `<folder>/<file>` places the tree's files stand in.
    places: BTreeSet<String>,
}

/// Collect the module,
/// path and place ends the tree holds.
fn ends_in(paths_under_source: &[String]) -> PlacementEnds {
    let mut modules: BTreeSet<String> = BTreeSet::new();
    let mut paths: BTreeSet<String> = BTreeSet::new();
    let mut places: BTreeSet<String> = BTreeSet::new();
    for under in paths_under_source {
        let _ = modules.insert(module_of(under));
        let _ = paths.insert(under.clone());
        let folder: String = folder_of(under);
        let file: String = place_file_of(under);
        let _ = places.insert(standing_key(&folder, &file));
    }
    return PlacementEnds {
        modules,
        paths,
        places,
    };
}

/// Record one row's place and whether the tree holds either of its ends.
fn record_row(
    kind: RowKind,
    key: &str,
    row: &PlacementRow,
    stands_at_the_old_end: bool,
    ends: &PlacementEnds,
    rows_at_neither_end: &mut Vec<RowAtNeitherEnd>,
    by_place: &mut BTreeMap<String, Vec<String>>,
) {
    let place: String = standing_key(&row.folder, &row.file);
    if !stands_at_the_old_end && !ends.places.contains(&place) {
        rows_at_neither_end.push(RowAtNeitherEnd {
            kind,
            key: key.to_string(),
            row: row.clone(),
        });
    }
    let keys = by_place.entry(place).or_default();
    keys.push(format!("{}:{key}", kind.text()));
}

/// Read the two faults of the plan's placement data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// faultsOf({ data, pathsUnderSource });
/// ```
pub fn faults_of(
    data: &PlacementData,
    paths_under_source: &[String],
) -> PlacementFaults {
    let ends: PlacementEnds = ends_in(paths_under_source);
    let mut rows_at_neither_end: Vec<RowAtNeitherEnd> = Vec::new();
    let mut by_place: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (key, row) in &data.placements {
        record_row(
            RowKind::Planning,
            key,
            row,
            ends.modules.contains(key),
            &ends,
            &mut rows_at_neither_end,
            &mut by_place,
        );
    }
    for (key, row) in &data.decided {
        record_row(
            RowKind::Decided,
            key,
            row,
            ends.paths.contains(key),
            &ends,
            &mut rows_at_neither_end,
            &mut by_place,
        );
    }
    let mut places_two_rows_name: Vec<PlaceTwoRowsName> = Vec::new();
    for (place, keys) in by_place {
        if keys.len() < 2 {
            continue;
        }
        places_two_rows_name.push(PlaceTwoRowsName {
            place,
            rows: keys,
        });
    }
    places_two_rows_name.sort_by(|left, right| {
        return left.place.cmp(&right.place);
    });
    return PlacementFaults {
        rows_at_neither_end,
        places_two_rows_name,
    };
}
