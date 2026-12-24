//! What:
//!  The path helpers of the source-folder mover:
//!  target folder paths,
//!  module prefixes,
//!  last segments,
//!  level removal and link targets.
//! Why:
//!  The mover,
//!  the allow-list branches and the link re-aiming all name one folder through these same Node path rules.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-path-of-each-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { linkTargetAfterTheMove, withoutLevel } from './native-source-folder-move-the-path-of-each-move.ts';
//! ```

/// Import JavaScript's code-unit string ordering.
use crate::sidecar_locks_collation::sort_code_units;
/// Import the Node path helpers.
use crate::source_move_model_node_paths::node_join;
/// What:
///  `node_relative` spells one path relative to another by Node's rules.
///  Its sibling `node_join` builds a path from its parts instead.
/// Why:
///  a moved link's new target is spelled relative to the link's new folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = nodeRelative({ from: linkFolder, to: oldTarget });
/// ```
use crate::source_move_model_node_paths::node_relative;
/// Import the placement record the folder map reads.
use crate::source_placement::FilePlacement;
/// Import Node's dirname helper already shared by the placement readers.
use crate::source_placement_reading_where_a_file_stands::dirname_of;
/// Import sorted maps for folder paths.
use std::collections::BTreeMap;

/// The inputs of the link target rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LinkTargetInput = { oldTarget; newLink; crateRoot; sourceFolder; sourceRoot; levelTake; folderPaths };
/// ```
pub struct LinkTargetAfterTheMoveInput<'a> {
    /// The path the link pointed at.
    pub old_target: &'a str,
    /// The link's path after the move.
    pub new_link: &'a str,
    /// The crate's root.
    pub crate_root: &'a str,
    /// The moved folder's path under `src/`.
    pub source_folder: &'a str,
    /// The source root the move may take the level of.
    pub source_root: &'a str,
    /// Whether this move takes the source root's level.
    pub level_take: bool,
    /// The path each target folder has after the move.
    pub folder_paths: &'a BTreeMap<String, String>,
}

/// What:
///  The target one renamed link holds after the move,
///  written relative to the folder the link now stands in.
/// Why:
///  A link pointing at the split folder takes the target folder its new name spells;
///  another link keeps its target with the source root's level removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linkTargetAfterTheMove(input: LinkTargetInput): string
/// ```
pub fn link_target_after_the_move(input: &LinkTargetAfterTheMoveInput<'_>) -> String {
    // The folder the link pointed at, as a path under the crate's root.
    let under_the_crate: String = node_relative(input.crate_root, input.old_target);
    // The moved folder's own path under the crate's root.
    let moved_folder: String = format!("src/{}", input.source_folder);
    // Whether the link pointed at the moved folder or inside it.
    let inside_the_move: bool = under_the_crate == moved_folder
        || under_the_crate.starts_with(format!("{moved_folder}/").as_str());
    // The target folder the link's new name spells.
    let spelled: String = last_segment(node_relative(input.crate_root, input.new_link).as_str());
    // The folder the link points at after the move, as an absolute path.
    let folder: String = if inside_the_move {
        // The target folder path the move's map spells, or the spelled name.
        let moved_path: String = match input.folder_paths.get(&spelled) {
            Some(found) => found.clone(),
            None => spelled.clone(),
        };
        node_join(&[input.crate_root, "src", moved_path.as_str()])
    } else {
        // The same folder with the source root's level taken off when it goes.
        let kept: String = if input.level_take {
            without_level(under_the_crate.as_str(), input.source_root)
        } else {
            under_the_crate.clone()
        };
        node_join(&[input.crate_root, kept.as_str()])
    };
    return node_relative(dirname_of(input.new_link).as_str(), folder.as_str());
}

/// What:
///  One path under `src/` with the source root's level taken off its front.
/// Why:
///  A level take rewrites every path under the source root with that level gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function withoutLevel({ path, sourceRoot }: { path: string; sourceRoot: string }): string
/// ```
pub fn without_level(
    path: &str,
    source_root: &str,
) -> String {
    // The crate-owned path spelling with `src/` in front of the source root.
    let under_src: String = format!("src/{source_root}/");
    if let Some(rest) = path.strip_prefix(under_src.as_str()) {
        return format!("src/{rest}");
    }
    // The source root's own folder prefix for a path under `src/`.
    let prefix: String = format!("{source_root}/");
    return match path.strip_prefix(prefix.as_str()) {
        Some(rest) => rest.to_string(),
        None => path.to_string(),
    };
}

/// What:
///  One folder's path under `src/` after the move,
///  as an allow-list line writes it.
/// Why:
///  Only the source root's own level moves,
///  so every other folder keeps its path with that one level taken off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderAfterTheMove({ path, levelTake, sourceRoot }: { path: string; levelTake: boolean; sourceRoot: string }): string
/// ```
pub fn folder_after_the_move(
    path: &str,
    level_take: bool,
    source_root: &str,
) -> String {
    // The path with `src/` always in front of it.
    let under_src: String = if path.starts_with("src/") {
        path.to_string()
    } else {
        format!("src/{path}")
    };
    if level_take {
        return without_level(under_src.as_str(), source_root);
    }
    return under_src;
}

/// What:
///  The path of each target folder under `src/` after the move,
///  read from its files.
/// Why:
///  A link target and a folder-line rewrite need each target folder's folder path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetFolderPaths({ placements }: { placements: readonly FilePlacement[] }): ReadonlyMap<string, string>
/// ```
pub fn target_folder_paths(placements: &[FilePlacement]) -> BTreeMap<String, String> {
    // Each target folder's own path, keyed by its name.
    let mut paths: BTreeMap<String, String> = BTreeMap::new();
    for placement in placements {
        paths.insert(
            placement.target_folder.clone(),
            dirname_of(placement.target.as_str()),
        );
    }
    return paths;
}

/// What:
///  Every target folder the move writes,
///  each once,
///  in code unit order.
/// Why:
///  The allow-list fan-out reads each target folder in one stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetsOf({ placements }: { placements: readonly FilePlacement[] }): readonly string[]
/// ```
pub fn targets_of(placements: &[FilePlacement]) -> Vec<String> {
    // Each target folder once, in the order first seen.
    let mut targets: Vec<String> = Vec::new();
    for placement in placements {
        if !targets.contains(&placement.target_folder) {
            targets.push(placement.target_folder.clone());
        }
    }
    sort_code_units(targets.as_mut_slice());
    return targets;
}

/// What:
///  The module path a target folder's items are named by.
/// Why:
///  A `crate::` path joins the folder's path segments with double colons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modulePrefixOf({ path }: { path: string }): string { return path.split('/').join('::'); }
/// ```
pub fn module_prefix_of(path: &str) -> String {
    return path.replace('/', "::");
}

/// What:
///  Everything after the last slash of a path.
/// Why:
///  Every placement's target folder and file name are its last segments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastSegment({ path }: { path: string }): string { return path.slice(path.lastIndexOf('/') + 1); }
/// ```
pub fn last_segment(path: &str) -> String {
    return match path.rfind('/') {
        Some(at) => path[at + 1..].to_string(),
        None => path.to_string(),
    };
}
