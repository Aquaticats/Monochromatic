//! What:
//!  Each source folder's files as the mover's rule reads them,
//!  as the folder's own files and as its files with every folder below it.
//! Why:
//!  A sidecar's subject is looked for among a folder's own files,
//!  while the move's walk of a folder reads its files and every file below it.
//!  Captured from `the-crate-split-rounds-left-placements-the-trees-facts.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // filesOfEachFolderOf({ tree, testTargets })
//! ```

/// Import serialization for the captured folder-file record.
use serde::Serialize;
/// Import the shared source file record.
use crate::source_placement::SourceFile;
/// Import the module name helper.
use crate::source_placement_the_names_of_a_file::module_of_file;
/// Import the placement tree facts.
use crate::split_rust_source_paths_placement_facts::PlacementTree;
/// Import path helpers.
use crate::split_rust_source_paths_paths::{
    folder_of,
    is_sidecar,
};
/// Import the relative path calculation.
use crate::split_rust_source_paths_sources::name_in_tree;
/// Import ordered maps and sets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
///  A folder's own files and its files with every folder below it.
/// Why:
///  The mover reads a folder's own files when following a sidecar's subject
///  and every file below the folder when splitting its index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilesOfEachFolder = {
///   own: ReadonlyMap<string, readonly SourceFile[]>;
///   below: ReadonlyMap<string, readonly SourceFile[]>;
/// };
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct FilesOfEachFolder {
    /// The files each folder holds itself,
    /// keyed by its path under `src`.
    pub own: BTreeMap<String, Vec<SourceFile>>,
    /// The files each folder holds with every file below it,
    /// keyed by its path under `src`.
    pub below: BTreeMap<String, Vec<SourceFile>>,
}

// Sort one folder's files by the path each stands at.
fn sort_by_path(files: &mut [SourceFile]) {
    files.sort_by(|left, right| return left.path.cmp(&right.path));
    return;
}

/// What:
///  Build each source folder's files from one walked tree.
/// Why:
///  One walk answers both the mover's own folder lists and the sidecar subject
///  lookups,
///  with each file's module,
///  text,
///  sidecar fact,
///  test target fact and declarers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const files = filesOfEachFolderOf({ tree, testTargets });
/// ```
pub fn files_of_each_folder_of(
    tree: &PlacementTree,
    test_targets: &BTreeSet<String>,
) -> FilesOfEachFolder {
    // Each folder's own files, keyed by the folder path under `src`.
    let mut own_lists: BTreeMap<String, Vec<SourceFile>> = BTreeMap::new();
    for source in &tree.sources.sources {
        // The file's path under the crate's `src` folder.
        let under: String = name_in_tree(&tree.source_root, source.as_str());
        // The module the file name declares.
        let module: String = module_of_file(source.as_str());
        // The folder the file stands in.
        let named: String = folder_of(under.as_str());
        // The declaring files of the module's own `#[path]` name.
        let declared_by: Vec<String> = tree
            .declarers
            .get(&format!("{module}.rs"))
            .cloned()
            .unwrap_or_default();
        // The file as the mover's rule reads it.
        let one: SourceFile = SourceFile {
            path: under.clone(),
            module,
            text: tree
                .sources
                .texts
                .get(source.as_str())
                .cloned()
                .unwrap_or_default(),
            sidecar: is_sidecar(under.as_str()),
            test_target: test_targets.contains(under.as_str()),
            declared_by,
        };
        own_lists.entry(named).or_default().push(one);
    }
    for held in own_lists.values_mut() {
        sort_by_path(held);
    }
    // Each folder's files with every descendant folder's files added to its ancestors.
    let mut below_lists: BTreeMap<String, Vec<SourceFile>> = own_lists.clone();
    for (folder, own) in &own_lists {
        // The folder path read so far, empty at the crate root.
        let mut above: String = String::new();
        if folder.is_empty() {
            continue;
        }
        for segment in folder.split('/') {
            let with_below = below_lists.entry(above.clone()).or_default();
            with_below.extend(own.iter().cloned());
            above = if above.is_empty() {
                segment.to_string()
            } else {
                format!("{above}/{segment}")
            };
        }
    }
    for held in below_lists.values_mut() {
        sort_by_path(held);
    }
    return FilesOfEachFolder {
        own: own_lists,
        below: below_lists,
    };
}
