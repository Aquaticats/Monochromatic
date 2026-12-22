//! What:
//!  The tree facts a placement replaces the plan's data against:
//!  the modules standing in each folder,
//!  the declaring file of each declared module,
//!  every source path under `src` and the `#[path]` declarer map.
//! Why:
//!  The plan's data says where a file goes and nothing about the tree,
//!  so one walk of the sources answers both the tree and the mover's facts.
//!  Captured from `the-crate-split-rounds-left-placements-the-trees-facts.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // placementTreeOf({ sources, sourceRoot })
//! ```

/// Import the declaration record.
use crate::split_rust_source_paths_paths::Declaration;
/// Import the shared tree record.
use crate::split_rust_source_paths_placement_facts::PlacementTree;
/// Import the sidecar subject reader.
use crate::split_rust_source_paths_sidecar_subjects::subjects_of_sidecars;
/// Import the source walk record and path helper.
use crate::split_rust_source_paths_sources::{
    CrateSources,
    name_in_tree,
};
/// Import the standing module reader.
use crate::split_rust_source_paths_standing::modules_standing_in_each_folder_of;
/// Import the existing `#[path]` declaration reader.
use crate::source_placement_reading_the_source_tree::path_declarations_in;
/// Import ordered maps and sets for the tree facts.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import path types for the source root.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Read the tree's placement facts from one already-walked source record.
/// Why:
///  No file is read twice:
///  standing modules,
///  declared sidecar subjects and `#[path]` declarers all use the walk's own
///  source paths and texts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tree = placementTreeOf({ sources, sourceRoot });
/// ```
pub fn placement_tree_of(
    sources: &CrateSources,
    source_root: &Path,
) -> PlacementTree {
    // Each source's path under the crate's `src` folder, keyed by its absolute path.
    let mut under_of: BTreeMap<String, String> = BTreeMap::new();
    for file in &sources.sources {
        let _ = under_of.insert(
            file.clone(),
            name_in_tree(source_root, file.as_str()),
        );
    }
    // The standing modules of each source folder.
    let standing = modules_standing_in_each_folder_of(sources, source_root);
    // The subjects keyed by absolute declared path, as the source path reader names them.
    let absolute_subjects: BTreeMap<String, Declaration> =
        subjects_of_sidecars(sources, &under_of);
    // The same subjects keyed by the path under `src` a placement names them with.
    let mut subjects: BTreeMap<String, Declaration> = BTreeMap::new();
    for (declared, declaration) in absolute_subjects {
        let under: &String = match under_of.get(declared.as_str()) {
            Some(found) => found,
            None => continue,
        };
        let declaring_file: String = under_of
            .get(declaration.declaring_file.as_str())
            .cloned()
            .unwrap_or_default();
        let module: Option<String> = declaration.module;
        let _ = subjects.insert(
            under.clone(),
            Declaration {
                declaring_file,
                module,
            },
        );
    }
    // Every source path under the crate's `src` folder.
    let paths: BTreeSet<String> = under_of.values().cloned().collect();
    // Each source's relative path and text for the `#[path]` declaration reader.
    let mut files: Vec<(String, String)> = Vec::new();
    for source in &sources.sources {
        let relative: String = under_of.get(source.as_str()).cloned().unwrap_or_default();
        let text: String = sources
            .texts
            .get(source.as_str())
            .cloned()
            .unwrap_or_default();
        files.push((relative, text));
    }
    // The declaring files of each `#[path]` name, in source order.
    let declarers: BTreeMap<String, Vec<String>> = path_declarations_in(&files);
    return PlacementTree {
        standing,
        subjects,
        paths,
        sources: sources.clone(),
        source_root: PathBuf::from(source_root),
        declarers,
    };
}
