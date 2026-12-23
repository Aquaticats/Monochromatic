//! What:
//!  The `uses/` links a move renames,
//!  writes beside a standing folder or delegates to the files leaving.
//! Why:
//!  A link's target is a folder,
//!  and a split folder leaves one link per target whose files use it.
//!  Captured from `linkMoves` in `native-source-folder-move-the-link-moves-of-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { linkMoves } from './native-source-folder-move-the-link-moves-of-a-move.ts';
//! ```

/// Import the folder link planner.
use crate::source_move_visibility_links_of_a_move::folders_used;
/// What:
///  `uses_folder` says whether a folder's own files use one target folder,
///  read from the rewritten text.
///  Its sibling `folders_under` lists the folders that hold source files.
/// Why:
///  a link line is written only where the target's files actually use the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// usesFolder({ placements, newSourceText, folder, target, folderPaths, sourceRoot });
/// ```
use crate::source_move_visibility_links_of_a_move::uses_folder;
/// Import the files-leaving link planner.
use crate::source_move_visibility_links_of_files_leaving::links_of_the_files_leaving;
/// Import the source folder walkers and folder path helper.
use crate::source_move_visibility_source_paths::is_there;
/// What:
///  `without_level` is one path under `src/` with the source root's level taken off its front.
///  Its sibling `under_source_root` puts the source root in front instead.
/// Why:
///  a link written after a level take names the path without that level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withoutLevel({ path, sourceRoot, levelTake });
/// ```
use crate::source_move_visibility_source_paths::without_level;
/// What:
///  `entry_names_of` lists the immediate entry names one folder holds,
///  sorted and never read through a link.
///  Its sibling `folders_under` lists every folder below the source root.
/// Why:
///  the link planner walks each folder's own entries when it plants a new one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = await entryNamesOf({ folder });
/// ```
use crate::source_move_visibility_source_tree::entry_names_of;
/// What:
///  `folders_under` lists every folder under the crate's source root that holds source files,
///  including a group folder's own children.
///  Its sibling `entry_names_of` lists one folder's immediate entries.
/// Why:
///  the link planner adds a link to each folder whose files use the moved one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folders = await foldersUnder({ root, sourceRoot });
/// ```
use crate::source_move_visibility_source_tree::folders_under;
/// Import the narrow input and answer records.
use crate::source_move_visibility_types::LinkMovesAnswer;
/// What:
///  `LinkMovesInput` is the inputs one move's link planning reads:
///  the crate root,
///  placements,
///  texts and folder maps.
///  Its sibling `LinkMovesAnswer` is what the planner answers.
/// Why:
///  the link planner takes the placements and maps of the whole move in one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const input: LinkMovesInput = { crateRoot, sourceFolder, oldFolder, placements, newSourceText, sourceRoot, folderPaths, modulePaths, levelTake };
/// ```
use crate::source_move_visibility_types::LinkMovesInput;
/// What:
///  `MovedPath` is one moved path,
///  each end under the crate's root.
///  Its sibling `MadeLink` is one link the move writes rather than one moved path.
/// Why:
///  the link planner reports the removed link files among the move's moved paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const moved: MovedPath = { from, to };
/// ```
use crate::source_move_visibility_types::MovedPath;

/// The `uses/` links the move renames,
/// writes beside standing folders,
/// and removes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function linkMoves(input: LinkMovesInput): Promise<LinkMovesAnswer>
/// ```
pub fn link_moves(input: LinkMovesInput<'_>) -> Result<LinkMovesAnswer, std::io::Error> {
    if let Some(leaving) = input.leaving
        && !leaving.the_folder_goes
    {
        return links_of_the_files_leaving(&input, leaving);
    }
    // The target folders the move writes,
    // each once,
    // in placement order.
    let mut targets: Vec<String> = Vec::new();
    for placement in input.placements {
        if !targets.contains(&placement.target_folder) {
            targets.push(placement.target_folder.clone());
        }
    }
    // The folders each target folder's moved files use.
    let used_by_target = folders_used(
        input.placements,
        input.new_source_text,
        input.old_folder,
    );
    // Every link the move renames.
    let mut links: Vec<MovedPath> = Vec::new();
    // The moved folder's own uses folder.
    let old_uses_folder = input
        .crate_root
        .join("src")
        .join(input.source_folder)
        .join("uses");
    if is_there(&old_uses_folder)? {
        for entry in entry_names_of(&old_uses_folder)? {
            if targets.contains(&entry) {
                continue;
            }
            for target in &targets {
                // Whether this target folder's files use the entry's folder.
                let used: bool = used_by_target
                    .get(target)
                    .is_some_and(|names| return names.contains(&entry));
                if !used {
                    continue;
                }
                // The target folder's path under `src/`.
                let target_path: &str = match input.folder_paths.get(target) {
                    Some(found) => found.as_str(),
                    None => target.as_str(),
                };
                links.push(MovedPath {
                    from: format!(
                        "src/{}/uses/{entry}",
                        input.source_folder
                    ),
                    to: format!("src/{target_path}/uses/{entry}"),
                });
            }
        }
    }
    for folder in folders_under(input.crate_root, input.source_root)? {
        if folder == input.source_folder {
            continue;
        }
        // The other folder's standing link to the moved folder.
        let old_link = input
            .crate_root
            .join("src")
            .join(&folder)
            .join("uses")
            .join(input.old_folder);
        if !is_there(&old_link)? {
            continue;
        }
        // The target folders whose files use the moved folder.
        let mut used: Vec<String> = Vec::new();
        for target in &targets {
            if uses_folder(
                input.new_source_text,
                &folder,
                target,
                input.module_paths,
            ) {
                used.push(target.clone());
            }
        }
        // The target folders the link is made for,
        // and the first one when none uses it.
        let each: Vec<String> = if used.is_empty() {
            targets.iter().take(1).cloned().collect()
        } else {
            used
        };
        // The link's own folder after the level take.
        let link_folder: String = if input.level_take {
            without_level(&folder, input.source_root)
        } else {
            folder.clone()
        };
        for target in each {
            links.push(MovedPath {
                from: format!("src/{folder}/uses/{}", input.old_folder),
                to: format!("src/{link_folder}/uses/{target}"),
            });
        }
    }
    return Ok(LinkMovesAnswer {
        links,
        made: Vec::new(),
        removed: Vec::new(),
    });
}
