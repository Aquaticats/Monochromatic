//! What:
//!  Where one row of the plan's data puts a file inside its crate,
//!  the crate it stands in,
//!  and the last name a reading prints for a path.
//! Why:
//!  Reports compare a row's destination without printing host paths,
//!  and fold libraries into the program crate when the plan folds them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-placements-where-a-row-puts-a-file.ts
//! ```

/// Import the current target shelf record.
use crate::crate_loop_placement_data::TargetStands;
/// Import the shape one placement row is read in.
///
/// What:
///     `PlacementRow` is one placement row:
///     crate,
///     target folder and new file name;
///     its sibling `source_placement::PlacementRow` is the mover's own type of the same shape.
/// Why:
///     a report names the row whose destination it prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlacementRow } from './crate-loop-reading-steps.ts';
/// ```
use crate::crate_loop_reading_steps::PlacementRow;
/// Import the target folder standing reader.
use crate::split_placement_destinations_target_folder_rules::standing_of;
/// Import ordered sets and host path handling.
use std::collections::BTreeSet;
/// Import the borrowed filesystem path type.
///
/// What:
///     `Path` is a borrowed filesystem path,
///     and `PathBuf` is its owned sibling;
///     its sibling a `&str` would keep the platform separator in the last name.
/// Why:
///     the last name a report prints is read from the path's own last component.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basename } from 'node:path';
/// ```
use std::path::Path;

/// The program crate's own name in the placement data.
pub const PROGRAM_CRATE: &str = "cli";

/// Where one row puts a file:
/// the folder inside its crate and the file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetPath {
    /// The folder's path inside its crate,
    /// and the empty text for a file at the crate's root.
    pub folder: String,
    /// The file name the move gives it,
    /// and the empty text for a row that names none.
    pub file: String,
    /// The `crate/folder` key the shelf file holds no row for,
    /// absent when it holds one.
    pub missing: Option<String>,
}

/// Where one row of the plan's data puts a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// targetPathOf({ row, stands });
/// ```
pub fn target_path_of(
    row: &PlacementRow,
    stands: &TargetStands,
) -> TargetPath {
    let standing = standing_of(row, stands);
    let file: String = if row.file.is_empty() {
        String::new()
    } else {
        format!("{}.rs", row.file)
    };
    return TargetPath {
        folder: standing.folder,
        file,
        missing: standing.missing,
    };
}

/// The crate a row's file stands in after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// crateOfRow({ row, folded });
/// ```
pub fn crate_of_row(
    row: &PlacementRow,
    folded: &BTreeSet<String>,
) -> String {
    if row.crate_name == PROGRAM_CRATE || folded.contains(&row.crate_name) {
        return PROGRAM_CRATE.to_string();
    }
    return row.crate_name.clone();
}

/// The last name of a path,
/// which a reading prints instead of the path itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lastNameOf(path);
/// ```
pub fn last_name_of(path: &str) -> String {
    return Path::new(path)
        .file_name()
        .and_then(|name| return name.to_str())
        .unwrap_or("")
        .to_string();
}
