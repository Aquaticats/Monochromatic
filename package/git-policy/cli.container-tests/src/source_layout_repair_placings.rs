//! What:
//!  Where the files whose own names are given stand after the plan's placement.
//! Why:
//!  The repair control asks where a moved toolchain test file is placed,
//!  and a file no row places is named apart rather than silently dropped.
//!  Captured from `package/git-policy/cli/bin/the-repair-librarys-test-files-name-no-program-file.unit.test.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placingsOfFilesNamed({ root, names });
//! ```

/// Import serialization for captured placings.
use serde::Serialize;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the repair placement reader.
use crate::source_layout_repair_placement::repair_placement_of;
/// Import the repair layout failure.
use crate::source_layout_repair_error::RepairLayoutError;

/// What:
///  One source file with the crate and folder its row sends it to.
/// Why:
///  The repair control asserts on the crate and folder of a moved file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Placing = { under: string; crate: string; folder: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Placing {
    /// The file's path under the crate's `src`,
    /// which the control compares with the row's own answer.
    pub under: String,
    /// The crate the row names,
    /// serialised under the plain key `crate` because `crate` is a keyword in Rust.
    #[serde(rename = "crate")]
    pub crate_name: String,
    /// The target folder the row names,
    /// which is the folder the file is sent to inside the crate.
    pub folder: String,
}

/// What:
///  The files the names reached,
///  their placings and the unplaced paths.
/// Why:
///  Both lists are compared,
///  so a name that finds nothing is visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlacingsFound = { placings: Placing[]; unplaced: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlacingsFound {
    /// The files a row places,
    /// in name and walk order.
    pub placings: Vec<Placing>,
    /// The paths the names reached that no row places,
    /// kept so a name that finds no row is visible rather than dropped.
    pub unplaced: Vec<String>,
}

/// What:
///  Place every crate source whose own name is one of the given names.
/// Why:
///  A control names a file by its name alone and reads its planned crate and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// placingsOfFilesNamed({ root, names });
/// ```
pub fn placings_of_files_named(
    root: &Path,
    names: &[String],
) -> Result<PlacingsFound, RepairLayoutError> {
    let placement = repair_placement_of(root)?;
    let mut placings: Vec<Placing> = Vec::new();
    let mut unplaced: Vec<String> = Vec::new();
    for file in &placement.files {
        let absolute: PathBuf = placement.source_root.join(file.path.as_str());
        let absolute_text: String = absolute.to_string_lossy().into_owned();
        let matched: bool = names
            .iter()
            .any(|name| return absolute_text.ends_with(&format!("/{name}")));
        if !matched {
            continue;
        }
        match placement.row_of(file)? {
            Some(row) => placings.push(Placing {
                under: file.path.clone(),
                crate_name: row.crate_name,
                folder: row.folder,
            }),
            None => unplaced.push(file.path.clone()),
        }
    }
    return Ok(PlacingsFound {
        placings,
        unplaced,
    });
}
