//! What:
//!  The two names a source move must not type and the edition it formats with,
//!  read from the planning data,
//!  the libraries file and the crate's own manifest.
//! Why:
//!  The program crate's name and the source root are facts of the tree and its data,
//!  never constants a move repeats.
//!  Captured from `package/git-policy/cli/bin/native-source-layout.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readSourceLayout, type SourceLayout } from './native-source-layout.ts';
//! ```

/// Import serialization for captured answers.
use serde::Serialize;
/// Import the manifest path reader.
use crate::source_layout_manifest_paths::manifest_paths;
/// Import the crate name rules.
use crate::source_layout_crate_names::{
    data_crate_names,
    program_crate,
};
/// Import the layout refusal type.
use crate::source_layout_error::{
    SourceLayoutError,
    SourceLayoutReadError,
};
/// Import the libraries file reader.
use crate::source_layout_lifted_crates::{
    LiftedCrates,
    read_lifted_crates,
};
/// Import the source folder reader.
use crate::source_layout_source_folder::source_folder;
/// Import the planning data reader.
use crate::source_placement_reading_the_planning_data::read_placement_data;
/// Import path types.
use std::path::Path;
/// Re-export the manifest path reader,
/// the root path helper and the tree walk.
pub use crate::source_layout_manifest_paths::manifest_paths as manifest_paths_of;
/// What:
///  `source_tree_files` walks one folder and lists every file in its code-unit order.
///  Its sibling a plain recursive walk would follow links and order by locale.
/// Why:
///  a caller of this module lists a source tree without reaching the tree walk module itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { sourceTreeFiles } from './native-source-tree.ts';
/// ```
pub use crate::source_layout_source_tree::source_tree_files;
/// What:
///  `under_source_root` turns a path relative to the crate root into a path under the source root.
///  Its sibling joining the strings here would repeat its separator and prefix rules.
/// Why:
///  a caller of this module names a placed file's path without reaching the placement module itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { underSourceRoot } from './native-source-placement.ts';
/// ```
pub use crate::source_placement_the_path_a_placed_file_takes::under_source_root;

/// What:
///  The program crate's name,
///  the source root and the crate's edition.
/// Why:
///  One read answers every name a source move must not type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SourceLayout = { programCrate: string; sourceFolder: string; edition: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceLayout {
    /// The program crate's name as the placement data spells it,
    /// which a moved source must not keep typing as its old crate name.
    pub program_crate: String,
    /// The source root's path under `src/`,
    /// empty when the root is `src/` itself.
    pub source_folder: String,
    /// The Rust edition the crate's manifest declares,
    /// which decides what paths moved sources may write.
    pub edition: String,
}

/// What:
///  Read the program crate's name,
///  the source root and the edition.
/// Why:
///  The mover reads all three from one call over the data and the manifest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readSourceLayout({ crateRoot, dataPath, liftsPath });
/// ```
pub fn read_source_layout(
    crate_root: &Path,
    data_path: &Path,
    lifts_path: &Path,
) -> Result<SourceLayout, SourceLayoutReadError> {
    // The planning data, whose rows and folder targets name every crate.
    let data = read_placement_data(data_path).map_err(SourceLayoutReadError::PlacementData)?;
    // The two lists of the libraries file.
    let lifts: LiftedCrates = read_lifted_crates(lifts_path).map_err(|error| {
        return SourceLayoutReadError::Layout(SourceLayoutError::new(error.message()));
    })?;
    // The crate's manifest path and whole text.
    let manifest_path = crate_root.join("Cargo.toml");
    let manifest_text: String = match std::fs::read_to_string(&manifest_path) {
        Ok(read) => read,
        Err(error) => {
            return Err(SourceLayoutReadError::ManifestRead {
                path: manifest_path.to_string_lossy().into_owned(),
                reason: error.to_string(),
            });
        }
    };
    // The manifest's source paths and edition.
    let manifest = manifest_paths(manifest_text.as_str());
    // Every crate name the planning data spells.
    let placement_crates: Vec<&str> = data
        .placements
        .values()
        .map(|row| return row.crate_name.as_str())
        .collect();
    let folder_targets: Vec<&str> = data
        .folder_placement
        .values()
        .flatten()
        .map(|target| return target.target.as_str())
        .collect();
    let crate_names: Vec<String> = data_crate_names(&placement_crates, &folder_targets);
    let program: String = program_crate(&crate_names, &lifts.lifted, &lifts.folded)
        .map_err(SourceLayoutReadError::Layout)?;
    let source: String = source_folder(&manifest.paths).map_err(SourceLayoutReadError::Layout)?;
    let edition: String = if manifest.edition.is_empty() {
        "2021".to_string()
    } else {
        manifest.edition
    };
    return Ok(SourceLayout {
        program_crate: program,
        source_folder: source,
        edition,
    });
}
