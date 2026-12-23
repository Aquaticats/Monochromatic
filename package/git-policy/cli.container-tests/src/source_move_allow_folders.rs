//! What:
//!  The folders an allow-list line names:
//!  module paths,
//!  source folders,
//!  groups,
//!  entries,
//!  shelves and text use.
//! Why:
//!  Allow-list branches ask whether a folder stands inside another,
//!  which entry a target folder belongs to and whether rewritten text names a folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { modulePathOfFolder, sourceFoldersInside, groupPathsOf, entryOf, textNamesFolder, targetUsesFolder, shelvesOfTheMove } from './native-source-folder-move-the-folders-a-line-names.ts';
//! ```

/// Import filesystem reading for direct child folders.
use std::fs;
/// Import paths for injected crate roots.
use std::path::Path;
/// Import the ordered map for folder paths.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import the ordered set for child folder names.
use crate::source_move_allow_collections::OrderedStringSet;
/// Import the group record and its shelf kinds.
use crate::source_placement_group_record::{
    ShelfKind,
    TheGroupOfEachTargetFolder,
};
/// Import placement records and target paths.
use crate::source_move_allow_model::AllowFilePlacement;
/// Import the shared production-text and folder-name readers.
use crate::source_move_allow_text::{
    dirname,
    module_path_of_folder,
    production_text_of,
    sort_code_units,
    target_path_under_src,
    targets_of,
    text_names_folder,
    under_source_root_path,
};

/// Re-export the module-path helper from the allow-list text helpers.
pub use crate::source_move_allow_text::module_path_of_folder as folder_module_path;

/// The names of folders standing directly inside one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function sourceFoldersInside({ crateRoot, folder }) { const names = new Set(); try { const entries = await readdir(join(crateRoot, 'src', folder), { withFileTypes: true }); for (const entry of entries) { if (!entry.isDirectory() || entry.name === 'uses') continue; names.add(entry.name); } } catch (error) { if (error.code === 'ENOENT') return names; throw error; } return names; }
/// ```
pub fn source_folders_inside(
    crate_root: &Path,
    folder: &str,
) -> Result<OrderedStringSet, std::io::Error> {
    let mut names: OrderedStringSet = OrderedStringSet::new();
    let below = crate_root.join("src").join(folder);
    let entries = match fs::read_dir(below) {
        Ok(found) => found,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Ok(names);
            }
            return Err(error);
        }
    };
    for entry_result in entries {
        let entry = entry_result?;
        let file_type = entry.file_type()?;
        if !file_type.is_dir() {
            continue;
        }
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name == "uses" {
            continue;
        }
        names.insert(name);
    }
    return Ok(names);
}

/// Every group folder the target tree holds,
/// each as a path under `src/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function groupPathsOf({ group, sourceRoot, levelTake }) { const paths = []; const pathOf = (name) => levelTake ? name : underSourceRoot({ sourceFolder: sourceRoot, path: name }); for (const [name, shelf] of group.shelves) if (shelf.kind === 'group') paths.push(pathOf(name)); for (const library of group.libraries.values()) if (library.holds_target_folders && library.stands === 'lifted') paths.push(pathOf(library.spelled_as)); return paths; }
/// ```
pub fn group_paths_of(
    group: &TheGroupOfEachTargetFolder,
    source_root: &str,
    level_take: bool,
) -> Vec<String> {
    let mut paths: Vec<String> = Vec::new();
    for (name, shelf) in &group.shelves {
        if shelf.kind != ShelfKind::Group {
            continue;
        }
        paths.push(path_of_group_folder(name, source_root, level_take));
    }
    for library in group.libraries.values() {
        if library.holds_target_folders && library.stands == "lifted" {
            paths.push(path_of_group_folder(
                library.spelled_as.as_str(),
                source_root,
                level_take,
            ));
        }
    }
    return paths;
}

/// One shelf or library folder path,
/// raised one level when the move takes the level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// levelTake ? name : underSourceRoot({ sourceFolder: sourceRoot, path: name });
/// ```
fn path_of_group_folder(
    name: &str,
    source_root: &str,
    level_take: bool,
) -> String {
    if level_take {
        return name.to_string();
    }
    return under_source_root_path(source_root, name);
}

/// The outermost group above one folder,
/// or the folder itself outside every group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryOf({ path, groups }) { const above = groups.filter((group) => path === group || path.startsWith(`${group}/`)).toSorted((a, b) => a.split('/').length - b.split('/').length); return above[0] ?? path; }
/// ```
pub fn entry_of(
    path: &str,
    groups: &[String],
) -> String {
    let mut above: Vec<&String> = Vec::new();
    for group in groups {
        if path == group.as_str() || path.starts_with(&format!("{group}/")) {
            above.push(group);
        }
    }
    above.sort_by(|left, right| {
        return left.split('/').count().cmp(&right.split('/').count());
    });
    match above.first() {
        Some(found) => return (*found).clone(),
        None => return path.to_string(),
    }
}

/// Whether one target folder's moved files use a folder,
/// read from rewritten text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function targetUsesFolder({ placements, newSourceText, target, folder, folderPaths, sourceRoot }) { for (const placement of placements) { if (placement.targetFolder !== target) continue; const standing = `src/${placement.source}`; if (textNamesFolder({ text: productionTextOf({ text: newSourceText.get(standing) ?? '', path: standing }), folder, sourceRoot, sourcePaths: [...newSourceText.keys()], folderPaths })) return true; } return false; }
/// ```
pub fn target_uses_folder(
    placements: &[AllowFilePlacement],
    new_source_text: &OrderedStringMap<String>,
    target: &str,
    folder: &str,
    folder_paths: &OrderedStringMap<String>,
    source_root: &str,
) -> bool {
    let source_paths: Vec<String> = new_source_text.keys().cloned().collect();
    for placement in placements {
        if placement.target_folder != target {
            continue;
        }
        let standing: String = format!("src/{}", placement.source);
        let text: String = match new_source_text.get(&standing) {
            Some(found) => production_text_of(found, &standing),
            None => production_text_of("", &standing),
        };
        if text_names_folder(
            &text,
            folder,
            source_root,
            &source_paths,
            folder_paths,
        ) {
            return true;
        }
    }
    return false;
}

/// The shelves one move's target folders stand under,
/// each once,
/// in code-unit order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shelvesOfTheMove({ placements, folderPaths }) { const shelves = new Set(targetsOf({ placements }).map((target) => dirname(folderPaths.get(target) ?? target))); return [...shelves].filter((path) => path !== '.' && path !== '').toSorted(); }
/// ```
pub fn shelves_of_the_move(
    placements: &[AllowFilePlacement],
    folder_paths: &OrderedStringMap<String>,
) -> Vec<String> {
    let mut shelves: Vec<String> = Vec::new();
    for target in targets_of(placements) {
        let named: &String = match folder_paths.get(&target) {
            Some(found) => found,
            None => &target,
        };
        let shelf: String = dirname(named.as_str());
        if shelf == "." || shelf.is_empty() {
            continue;
        }
        shelves.push(shelf);
    }
    let mut unique = crate::source_move_allow_text::first_of_each(&shelves);
    sort_code_units(&mut unique);
    return unique;
}

/// Re-export the module path helper so callers find it on the folder module too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// modulePathOfFolder({ path, sourceRoot });
/// ```
pub fn folder_module_path_of(
    path: &str,
    source_root: &str,
) -> String {
    return module_path_of_folder(path, source_root);
}

/// Re-export the text folder name reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// textNamesFolder(options);
/// ```
pub fn folder_text_names_folder(
    text: &str,
    folder: &str,
    source_root: &str,
    source_paths: &[String],
    folder_paths: &OrderedStringMap<String>,
) -> bool {
    return text_names_folder(
        text,
        folder,
        source_root,
        source_paths,
        folder_paths,
    );
}

/// The target path of one target folder,
/// including `src/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `src/${folderPaths.get(target) ?? target}`;
/// ```
pub fn folder_target_path(
    folder_paths: &OrderedStringMap<String>,
    target: &str,
) -> String {
    return target_path_under_src(folder_paths, target);
}
