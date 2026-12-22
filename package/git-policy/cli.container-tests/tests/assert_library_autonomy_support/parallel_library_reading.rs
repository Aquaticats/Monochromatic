//! What:
//!  Live and fixture readings of the parallel library's placement rows,
//!  its package sources and the program crate's sources.
//! Why:
//!  The TypeScript controls assert these facts over the checkout;
//!  the readers live in the ported repair placement operation and source walk.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const placement = await repairPlacementOf({ root });
//! const files = await sourceTreeFiles({ root: packageSrc });
//! ```

use git_policy_cli_container_tests::source_layout_repair_placement::repair_placement_of;
use git_policy_cli_container_tests::source_layout_source_tree::source_tree_files;
use git_policy_cli_container_tests::source_placement::PlacementRow;
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

/// The facts one parallel-library placement reading answers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParallelLibraryRows {
    // How many rows the placement data writes for the library.
    pub row_count: usize,
    // The target folders those rows name.
    pub folders: BTreeSet<String>,
    // Every row whose file is missing from the package or still in the program crate.
    pub amiss: Vec<String>,
}

// The basename of one path as text.
fn basename_of(path: &Path) -> Option<String> {
    let name = path.file_name()?;
    return Some(name.to_string_lossy().into_owned());
}

/// Read the library's rows and compare their files with both crate trees.
///
/// What:
///  filters both placement maps for the library,
///  collects the package's source basenames and the program crate's source
///  basenames,
///  and names each row whose file is missing or still in the program crate.
/// Why:
///  The live control and its negative fixtures share one guard so a moved row
///  or file changes the answer it returns.
pub fn parallel_library_rows_of(
    root: &Path,
    library: &str,
) -> Result<ParallelLibraryRows, String> {
    // What: Every placement fact and source file of this root.
    // Why:  Both the row maps and the program crate's sources come from it.
    let placement = repair_placement_of(root).map_err(|error| return error.to_string())?;
    // What: Every row of both maps whose crate is this library.
    // Why:  The TypeScript control filters the same two maps by crate.
    let mut rows: Vec<&PlacementRow> = Vec::new();
    for row in placement.data.placements.values().chain(placement.decided.values()) {
        if row.crate_name == library {
            rows.push(row);
        }
    }
    // What: The library package's source folder.
    // Why:  Every row's file must stand in that package's `src`.
    let package_source: PathBuf = root
        .join("package")
        .join(library)
        .join("core-rust")
        .join("src");
    // What: Every file of the library package's source tree.
    // Why:  The rows are checked by the basename each file stands under.
    let walked = source_tree_files(package_source.as_path()).map_err(|error| return error.to_string())?;
    // What: The package's file basenames.
    // Why:  A row's file name plus `.rs` must appear among these.
    let mut held: BTreeSet<String> = BTreeSet::new();
    for path in walked {
        if let Some(name) = basename_of(path.as_path()) {
            let _ = held.insert(name);
        }
    }
    // What: The program crate's source basenames.
    // Why:  A row whose file still stands there breaks the lift.
    let mut program: BTreeSet<String> = BTreeSet::new();
    for source in &placement.crate_sources.sources {
        if let Some(name) = basename_of(Path::new(source.as_str())) {
            let _ = program.insert(name);
        }
    }
    // What: The folders the rows name and the rows that fail the placement rule.
    // Why:  Both the fixed folder and the per-row placement are controls.
    let mut folders: BTreeSet<String> = BTreeSet::new();
    let mut amiss: Vec<String> = Vec::new();
    for row in &rows {
        let _ = folders.insert(row.folder.clone());
        // What: The file name a row places, with its Rust ending.
        // Why:  The package and program source sets hold file names with endings.
        let file_name: String = format!("{}.rs", row.file);
        if !held.contains(file_name.as_str()) || program.contains(file_name.as_str()) {
            amiss.push(format!("{}/{}", row.folder, row.file));
        }
    }
    return Ok(ParallelLibraryRows {
        row_count: rows.len(),
        folders,
        amiss,
    });
}

/// Read every target place of the placement row for one file name.
///
/// What:
///  filters both placement maps by the row's file name and returns each
///  `crate/folder` target.
/// Why:
///  The live control asserts the one target of the awaited Git step,
///  and a negative copy moves its row elsewhere.
pub fn placing_targets_of_file(
    root: &Path,
    file_name: &str,
) -> Result<Vec<String>, String> {
    // What: Every placement fact of this root.
    // Why:  The row may be written in the planning map or a decided row.
    let placement = repair_placement_of(root).map_err(|error| return error.to_string())?;
    // What: The target strings of the matching rows.
    // Why:  The TypeScript control compares the exact crate and folder list.
    let mut targets: Vec<String> = Vec::new();
    for row in placement.data.placements.values().chain(placement.decided.values()) {
        if row.file == file_name {
            targets.push(format!("{}/{}", row.crate_name, row.folder));
        }
    }
    return Ok(targets);
}
