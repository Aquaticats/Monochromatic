//! What:
//!  The target folder maps and nested-folder rewrite pairs a move plans.
//! Why:
//!  Rewrites and widening read each target folder's path,
//!  module path and placed file folder from one set of maps,
//!  and a nested folder's whole path is rewritten once per folder.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-folder-paths-of-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { nestedFolderRewritesOf, theFolderMapsOf } from './native-source-folder-move-the-folder-paths-of-a-move.ts';
//! ```

/// Import the moved path,
/// rewrite and module-prefix records and helper.
use crate::source_move_model_boundaries::FolderModulePaths;
/// What:
///  `node_relative` spells one path relative to another by Node's rules.
///  Its sibling `node_join` builds a path from its parts instead.
/// Why:
///  each rewritten path is spelled relative to the crate root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const relative = nodeRelative({ from, to });
/// ```
use crate::source_move_model_node_paths::node_relative;
/// What:
///  `module_prefix_of` names the module path prefix of one moved file,
///  such as `crate::folder::file`.
///  Its sibling `target_folder_paths` gives each target folder's path rather than a module name.
/// Why:
///  the folder maps record each placed file's module prefix after the move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prefix = modulePrefixOf({ path });
/// ```
use crate::source_move_model_path_of_each_move::module_prefix_of;
/// What:
///  `target_folder_paths` answers the path of each target folder under `src/` after the move.
///  Its sibling `module_prefix_of` names a file's module path instead.
/// Why:
///  the folder maps read the target folder paths from the move's placements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const paths = targetFolderPaths({ placements });
/// ```
use crate::source_move_model_path_of_each_move::target_folder_paths;
/// What:
///  `MovedPath` is one path before and after the move.
///  Its sibling `PathRewrite` is one textual rewrite of a path rather than a pair of ends.
/// Why:
///  the nested folder rewrites are answered as moved paths for the folder maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moved: MovedPath = { from, to };
/// ```
use crate::source_move_model_records::MovedPath;
/// What:
///  `PathRewrite` is one textual rewrite of a path naming a moved file or folder.
///  Its sibling `MovedPath` is just the two ends of one moved path.
/// Why:
///  the folder maps return their rewrites in this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rewrites: PathRewrite[] = [];
/// ```
use crate::source_move_model_records::PathRewrite;
/// Import the placement records the maps read.
use crate::source_placement::FilePlacement;
/// What:
///  `dirname_of` is the directory part of one forward-slash path.
///  Its sibling `node_relative` is one path relative to another instead.
/// Why:
///  each folder's own path is read as the folder part of a file's path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = dirname(path);
/// ```
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import serialization support for the folder map record.
use serde::Serialize;
/// Import sorted maps for deterministic lookups.
use std::collections::BTreeMap;

/// What:
///  The maps a move reads a placed file's folders from.
/// Why:
///  One record carries the target folder paths,
///  module paths,
///  each file's folder and each moved file's new path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheFolderMaps = { folderPaths; modulePaths; folderOf; newPathOf };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TheFolderMaps {
    /// The path each target folder has after the move.
    pub folder_paths: BTreeMap<String, String>,
    /// The segments each target folder is named by after the move.
    pub module_paths: BTreeMap<String, String>,
    /// The target folder of each placed file keyed by its crate-root path.
    pub folder_of: BTreeMap<String, String>,
    /// The old path of each moved file mapped to its new path.
    pub new_path_of: BTreeMap<String, String>,
}

/// The inputs of the folder-map builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderMapsInput = { placements: readonly FilePlacement[]; placementMoved: readonly MovedPath[] };
/// ```
pub struct FolderMapsInput<'a> {
    /// The placements the move writes.
    pub placements: &'a [FilePlacement],
    /// The paths the move renames.
    pub placement_moved: &'a [MovedPath],
}

/// What:
///  The path each target folder has after the move and each placed file's folders.
/// Why:
///  Rewrites,
///  widening and the write plan all read these four maps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theFolderMapsOf({ placements, placementMoved }: FolderMapsInput): TheFolderMaps
/// ```
pub fn the_folder_maps_of(input: &FolderMapsInput<'_>) -> TheFolderMaps {
    // The path each target folder has after the move.
    let folder_paths: BTreeMap<String, String> = target_folder_paths(input.placements);
    // The module path each target folder is named by.
    let mut module_paths: BTreeMap<String, String> = BTreeMap::new();
    for placement in input.placements {
        module_paths.insert(
            placement.target_folder.clone(),
            placement.module_path.clone(),
        );
    }
    // The target folder of each placed file under the crate's root.
    let mut folder_of: BTreeMap<String, String> = BTreeMap::new();
    for placement in input.placements {
        folder_of.insert(
            format!("src/{}", placement.source),
            placement.target_folder.clone(),
        );
    }
    // The new path of each moved file keyed by its old path.
    let mut new_path_of: BTreeMap<String, String> = BTreeMap::new();
    for moved in input.placement_moved {
        new_path_of.insert(moved.from.clone(), moved.to.clone());
    }
    return TheFolderMaps {
        folder_paths,
        module_paths,
        folder_of,
        new_path_of,
    };
}

/// The inputs of the nested-folder rewrite builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NestedFolderRewritesInput = { placements; sourceFolder; sourceRoot; standing };
/// ```
pub struct NestedFolderRewritesInput<'a> {
    /// The placements the move writes.
    pub placements: &'a [FilePlacement],
    /// The folder the move was handed.
    pub source_folder: &'a str,
    /// The source root the folder stands below.
    pub source_root: &'a str,
    /// The path pairs the move has already written.
    pub standing: &'a [PathRewrite],
}

/// What:
///  The whole path of every folder standing inside the moved folder,
///  once per folder.
/// Why:
///  A brace group naming several re-exports writes the folder's path and no module of it,
///  so the folder's own path needs its rewrite pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nestedFolderRewritesOf(input: NestedFolderRewritesInput): readonly PathRewrite[]
/// ```
pub fn nested_folder_rewrites_of(
    input: &NestedFolderRewritesInput<'_>,
    folder_names: &dyn FolderModulePaths,
) -> Vec<PathRewrite> {
    // Each nested folder's pair, written once in placement order.
    let mut written: Vec<PathRewrite> = Vec::new();
    for placement in input.placements {
        // The folder the placed file stands in before the move.
        let source_folder_of_file: String = dirname_of(placement.source.as_str());
        // The nested folder's own path under the moved folder.
        let nested: String = node_relative(input.source_folder, source_folder_of_file.as_str());
        if nested.is_empty() || nested.starts_with("..") {
            continue;
        }
        // The module path the nested folder's old path names.
        let stood: String = module_prefix_of(
            folder_names
                .module_path_of_folder(source_folder_of_file.as_str(), input.source_root)
                .as_str(),
        );
        // The module path the nested folder's target is named by after the move.
        let goes: String = module_prefix_of(
            folder_names
                .module_path_of_folder(
                    dirname_of(placement.target.as_str()).as_str(),
                    input.source_root,
                )
                .as_str(),
        );
        // The whole source path of the nested folder.
        let folder_from: String = format!("src/{source_folder_of_file}/");
        // Whether an earlier pair already names this nested folder.
        let named: bool = input
            .standing
            .iter()
            .any(|one| return one.from == folder_from)
            || written.iter().any(|one| return one.from == folder_from);
        if named {
            continue;
        }
        // Each target folder the nested folder's files land in, once each.
        let mut target_folders: Vec<String> = Vec::new();
        for other in input.placements {
            if dirname_of(other.source.as_str()) != source_folder_of_file {
                continue;
            }
            // The target folder this sibling lands in.
            let target_folder: String = dirname_of(other.target.as_str());
            if !target_folders.contains(&target_folder) {
                target_folders.push(target_folder);
            }
        }
        written.push(PathRewrite {
            from: format!("{stood}::"),
            to: format!("{goes}::"),
            a_whole_path: None,
            a_list_of_every_target_folder: None,
        });
        // Whether one target folder stands for every file of the nested folder.
        let several_targets: bool = target_folders.len() > 1;
        written.push(PathRewrite {
            from: folder_from,
            to: format!("src/{}/", dirname_of(placement.target.as_str())),
            a_whole_path: None,
            a_list_of_every_target_folder: if several_targets { Some(true) } else { None },
        });
    }
    return written;
}
