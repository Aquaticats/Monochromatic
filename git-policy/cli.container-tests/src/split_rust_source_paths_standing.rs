//! What:
//!  The modules that stand in each source folder of the crate.
//! Why:
//!  The split rule joins a new module to the longest placed module prefix standing in the file's own source folder,
//!  so the folder's modules are a fact of the tree rather than of the plan.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-rounds-left-modules-standing-in-each-folder.ts
//! ```

/// Import the source path helpers and the standing rule.
use crate::split_rust_source_paths_paths::{
    folder_of,
    is_placed_by_its_own_row,
    module_of,
};
/// Import the source walk record and relative path helper.
use crate::split_rust_source_paths_sources::{
    CrateSources,
    name_in_tree,
};
/// Import ordered maps for folders and their modules.
use std::collections::BTreeMap;
/// Import path types for the source root.
use std::path::Path;

/// What:
///  The modules of each source folder,
///  keyed by the folder's path under `src`.
/// Why:
///  A folder can hold several modules,
///  and a caller asks one folder at a time while preserving source order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ModulesStandingInFolders = ReadonlyMap<string, readonly string[]>;
/// ```
pub type ModulesStandingInFolders = BTreeMap<String, Vec<String>>;

/// What:
///  Read the modules that stand in each source folder of one walked crate.
/// Why:
///  An old folder index and a sidecar take no row of their own,
///  so neither places a module the split rule can join.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// modulesStandingInEachFolderOf({ sources, sourceRoot });
/// ```
pub fn modules_standing_in_each_folder_of(
    sources: &CrateSources,
    source_root: &Path,
) -> ModulesStandingInFolders {
    // What: the standing modules found so far, folder by folder.
    let mut standing: ModulesStandingInFolders = BTreeMap::new();
    for file in &sources.sources {
        // What: this source's path under the crate's `src`.
        let under: String = name_in_tree(source_root, file.as_str());
        if !is_placed_by_its_own_row(under.as_str()) {
            continue;
        }
        // What: the folder the file stands in.
        let folder: String = folder_of(under.as_str());
        // What: the list of modules already read for that folder.
        let modules = standing.entry(folder).or_default();
        modules.push(module_of(under.as_str()));
    }
    return standing;
}
