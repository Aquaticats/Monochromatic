//! What:
//!  Which of a crate's files the plan's placement gives a library it lifts.
//! Why:
//!  A file the placement gives a lifted library keeps its own byte test,
//!  because after the lift it cannot call a file of the program.
//!  The placement and the lift order come from the existing readers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { librariesOf } from './the-crate-split-rounds-left-round-eight-libraries.ts';
//! ```

/// Import the existing crate-source record.
use crate::source_layout_repair_placement::RepairCrateSources;
/// Import the narrow placement boundary.
use crate::split_printed_manifest_names_placement::{
    lifted_libraries_in,
    placement_of,
};
/// Import the refusal type.
use crate::split_printed_manifest_names_reading_error::SplitPrintedManifestNamesReadError;
/// Import the tree path naming helper.
use crate::split_printed_manifest_names_text_and_paths::name_in_tree;
/// Import serialization for the captured answer.
use serde::Serialize;
/// Import the ordered set of lifted files.
use std::collections::BTreeSet;
/// Import path types for the files and the source root.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The files the placement gives a library the plan lifts,
///  and why no library's placement could be read when none could.
/// Why:
///  Round eight excuses a declaration in one of these files and refuses no tree for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedLibraryFiles = { readonly inLibraries: ReadonlySet<string>; readonly liftedProblem?: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiftedLibraryFiles {
    /// The absolute paths of the files whose crate the plan lifts.
    pub in_libraries: BTreeSet<PathBuf>,
    /// Why no library's placement could be read,
    /// absent when the data answered.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lifted_problem: Option<String>,
}

/// What:
///  Which of a crate's files the plan's placement gives a library it lifts.
/// Why:
///  Round eight asks the existing placement modules and the lifts decision
///  instead of carrying a second placement rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function librariesOf({ root, sources, sourceRoot, paths }: ...): LiftedLibraryFiles
/// ```
pub fn libraries_of(
    root: &Path,
    sources: &RepairCrateSources,
    source_root: &Path,
    paths: &[PathBuf],
) -> Result<LiftedLibraryFiles, SplitPrintedManifestNamesReadError> {
    if paths.is_empty() {
        return Ok(LiftedLibraryFiles {
            in_libraries: BTreeSet::new(),
            lifted_problem: None,
        });
    }
    // The placement of every file of the crate.
    let placement = placement_of(root, sources, source_root)?;
    // The lifts decision, which says which crates become libraries.
    let lists = lifted_libraries_in(root);
    if let Some(problem) = &lists.problem {
        return Ok(LiftedLibraryFiles {
            in_libraries: BTreeSet::new(),
            lifted_problem: Some(problem.clone()),
        });
    }
    // The files whose placement gives a lifted library.
    let mut in_libraries: BTreeSet<PathBuf> = BTreeSet::new();
    for path in paths {
        // The file's path under the crate's `src` folder.
        let relative: String = name_in_tree(source_root, path.as_path());
        // The crate the placement gives this file.
        let crate_name: String = match placement.placed_crate_of(relative.as_str()) {
            Some(found) => found,
            None => continue,
        };
        if lists.lifted.iter().any(|name| return name == &crate_name) {
            let _ = in_libraries.insert(path.clone());
        }
    }
    return Ok(LiftedLibraryFiles {
        in_libraries,
        lifted_problem: None,
    });
}
