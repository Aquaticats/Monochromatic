//! What:
//!  The `uses/` links of a folder that keeps standing when only some files leave.
//! Why:
//!  The standing folder keeps the links its kept files use,
//!  loses links no file uses,
//!  and each target folder gains links for the folders its files use.
//!  Captured from `linksOfTheFilesLeaving` in
//!  `native-source-folder-move-the-link-moves-of-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { linkMoves } from './native-source-folder-move-the-link-moves-of-a-move.ts';
//! ```

/// Import sorted collections for the link answer.
use std::collections::BTreeMap;
use std::collections::BTreeSet;

/// Import path types for link resolution.
use std::path::Path;

/// Import the folder-use graph and folder test.
use crate::source_move_visibility_links_of_a_move::folders_used;
use crate::source_move_visibility_links_of_a_move::uses_folder;
/// Import POSIX path arithmetic.
use crate::source_move_visibility_source_paths::is_there;
use crate::source_move_visibility_source_paths::relative_path;
use crate::source_move_visibility_source_paths::resolve_path;
use crate::source_move_visibility_source_paths::under_source_root;
/// Import the folder walkers.
use crate::source_move_visibility_source_tree::entry_names_of;
use crate::source_move_visibility_source_tree::folders_under;
/// Import records.
use crate::source_move_visibility_types::LeavingFilesInput;
use crate::source_move_visibility_types::LinkMovesAnswer;
use crate::source_move_visibility_types::LinkMovesInput;
use crate::source_move_visibility_types::MadeLink;
use crate::source_move_visibility_types::VisibilityPlacement;

/// The target folders the leaving files land in,
/// each once,
/// in placement order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetsOfLeaving(placements, leaving): string[]
/// ```
fn targets_of_leaving(
    placements: &[VisibilityPlacement],
    leaving: &LeavingFilesInput,
) -> Vec<String> {
    // The target folder names found so far.
    let mut targets: Vec<String> = Vec::new();
    for placement in placements {
        if !leaving.sources.contains(&placement.source) {
            continue;
        }
        if !targets.contains(&placement.target_folder) {
            targets.push(placement.target_folder.clone());
        }
    }
    return targets;
}

/// The placements that stay in the folder and do not leave.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function staying(placements, leaving): FilePlacement[] { return placements.filter((p) => !leaving.sources.includes(p.source)); }
/// ```
fn staying(
    placements: &[VisibilityPlacement],
    leaving: &LeavingFilesInput,
) -> Vec<VisibilityPlacement> {
    // The placements that stay.
    let mut result: Vec<VisibilityPlacement> = Vec::new();
    for placement in placements {
        if !leaving.sources.contains(&placement.source) {
            result.push(placement.clone());
        }
    }
    return result;
}

/// The placements whose files leave the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leavingPlacements(placements, leaving): FilePlacement[] { return placements.filter((p) => leaving.sources.includes(p.source)); }
/// ```
fn leaving_placements(
    placements: &[VisibilityPlacement],
    leaving: &LeavingFilesInput,
) -> Vec<VisibilityPlacement> {
    // The placements that leave.
    let mut result: Vec<VisibilityPlacement> = Vec::new();
    for placement in placements {
        if leaving.sources.contains(&placement.source) {
            result.push(placement.clone());
        }
    }
    return result;
}

/// The per-target-folder paths and module paths read from leaving placements.
struct LeavingTargetMaps {
    /// Target folder name to path under `src/`.
    paths: BTreeMap<String, String>,
    /// Target folder name to `crate::` module path.
    modules: BTreeMap<String, String>,
}

/// The target folder paths and module paths read from the leaving placements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leavingTargetMaps(leavingPlacements, sourceRoot): { paths: Map<string, string>; modules: Map<string, string> }
/// ```
fn leaving_target_maps(
    leaving: &[VisibilityPlacement],
    source_root: &str,
) -> LeavingTargetMaps {
    // The target folder paths.
    let mut paths: BTreeMap<String, String> = BTreeMap::new();
    // The target folder module paths.
    let mut modules: BTreeMap<String, String> = BTreeMap::new();
    for placement in leaving {
        // The module path with its `::` segments made into folders.
        let folder_path: String = placement.module_path.split("::").collect::<Vec<&str>>().join("/");
        paths.insert(
            placement.target_folder.clone(),
            under_source_root(source_root, &folder_path),
        );
        modules.insert(
            placement.target_folder.clone(),
            placement.module_path.clone(),
        );
    }
    return LeavingTargetMaps {
        paths,
        modules,
    };
}

/// The links one standing folder and its leaving files keep,
/// gain and lose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function linksOfTheFilesLeaving(input, leaving): LinkMovesAnswer
/// ```
pub fn links_of_the_files_leaving(
    input: &LinkMovesInput<'_>,
    leaving: &LeavingFilesInput,
) -> Result<LinkMovesAnswer, std::io::Error> {
    // The target folders the files that leave land in.
    let targets: Vec<String> = targets_of_leaving(input.placements, leaving);
    // The leaving placements.
    let leaving_list: Vec<VisibilityPlacement> =
        leaving_placements(input.placements, leaving);
    // The staying placements.
    let staying_list: Vec<VisibilityPlacement> = staying(input.placements, leaving);
    // Every folder a staying file uses.
    let staying_used = folders_used(&staying_list, input.new_source_text, input.old_folder);
    // The folder names any staying target folder uses.
    let mut used_by_the_folder: BTreeSet<String> = BTreeSet::new();
    for names in staying_used.values() {
        for name in names {
            used_by_the_folder.insert(name.clone());
        }
    }
    // The target paths and module paths of leaving placements.
    let target_maps: LeavingTargetMaps =
        leaving_target_maps(&leaving_list, input.source_root);
    // The folders each leaving target folder's files use.
    let used_by_target = folders_used(&leaving_list, input.new_source_text, input.old_folder);
    // Every link this move writes where no link stood.
    let mut made: Vec<MadeLink> = Vec::new();
    // Every link this move removes.
    let mut removed: Vec<String> = Vec::new();
    // The standing folder's own uses folder.
    let uses_folder_path = input
        .crate_root
        .join("src")
        .join(input.source_folder)
        .join("uses");
    // The folder the links stand in,
    // relative to the crate's source root.
    let source_base = input.crate_root.join("src");
    let entries: Vec<String> = if is_there(&uses_folder_path)? {
        entry_names_of(&uses_folder_path)?
    } else {
        Vec::new()
    };
    for entry in entries {
        // The standing link's own path.
        let at = input
            .crate_root
            .join("src")
            .join(input.source_folder)
            .join("uses")
            .join(&entry);
        // The target the link spells.
        let link_target = std::fs::read_link(&at)?;
        // The base folder the link stands in.
        let link_base: &Path = match at.parent() {
            Some(found) => found,
            None => Path::new("/"),
        };
        // Where the link points,
        // resolved against its own folder.
        let pointed_at_path = resolve_path(link_base, &link_target);
        // The pointed folder relative to `src/`.
        let pointed_at: String = relative_path(&source_base, &pointed_at_path);
        // The target folders whose files use the entry's folder.
        let mut each: Vec<String> = Vec::new();
        for target in &targets {
            // Whether this target folder's files use the entry's folder.
            let uses_it: bool = used_by_target
                .get(target)
                .is_some_and(|names| return names.contains(&entry));
            if uses_it {
                each.push(target.clone());
            }
        }
        if !used_by_the_folder.contains(&entry) && each.is_empty() {
            removed.push(format!("src/{}/uses/{entry}", input.source_folder));
        }
        for target in each {
            // The path the target folder has after the move.
            let fallback: String = match input.folder_paths.get(&target) {
                Some(found) => found.clone(),
                None => target.clone(),
            };
            let target_path: String = match target_maps.paths.get(&target) {
                Some(found) => found.clone(),
                None => fallback,
            };
            made.push(MadeLink {
                path: format!("src/{target_path}/uses/{entry}"),
                to: pointed_at.clone(),
            });
        }
    }
    for folder in folders_under(input.crate_root, input.source_root)? {
        if folder == input.source_folder {
            continue;
        }
        // The other folder's link to the standing folder.
        let old_link = input
            .crate_root
            .join("src")
            .join(&folder)
            .join("uses")
            .join(input.old_folder);
        if !is_there(&old_link)? {
            continue;
        }
        for target in &targets {
            if !uses_folder(
                input.new_source_text,
                &folder,
                target,
                &target_maps.modules,
            ) {
                continue;
            }
            // The target folder's path when known,
            // otherwise its own name.
            let to_path: String = match target_maps.paths.get(target) {
                Some(found) => found.clone(),
                None => target.clone(),
            };
            made.push(MadeLink {
                path: format!("src/{folder}/uses/{target}"),
                to: to_path,
            });
        }
    }
    return Ok(LinkMovesAnswer {
        links: Vec::new(),
        made,
        removed,
    });
}
