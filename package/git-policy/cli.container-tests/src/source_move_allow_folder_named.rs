//! What:
//!  The allow-list branch whose folder end stands inside the moved folder.
//! Why:
//!  A line naming a nested folder becomes one line per target folder the nested files land in,
//!  and only where a file that lands there names the group after the move.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { namesGroupOfAFolderInsideTheMovedOne } from './native-source-folder-move-a-folder-named-in-the-allow-list.ts';
//! ```

/// Import the ordered map for folder paths and source texts.
use crate::source_move_allow_collections::OrderedStringMap;
/// Import the answer and placement records.
use crate::source_move_allow_model::{
    AddedAllowLine,
    AllowFilePlacement,
    AllowLineAnswer,
};
/// Import folder shelves and target folders.
use crate::source_move_allow_folders::shelves_of_the_move;
/// Import the path and text helpers.
use crate::source_move_allow_text::{
    SourceFolderMoveRefusalError,
    folder_after_the_move,
    production_text_of,
    sort_code_units,
    target_path_under_src,
    targets_of,
    text_names_folder,
    word_of,
};

/// The lines a `names-group` line becomes when its folder stands inside the moved folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesGroupOfAFolderInsideTheMovedOne(input) { const named = wordOf({ words, position: 1 }); const inside = named.slice(oldPath.length + 1); const moved = placements.filter((p) => p.source.startsWith(`${sourceFolder}/${inside}/`)); if (moved.length === 0) return NOT_A_LINE_OF_THIS_BRANCH; const group = wordOf({ words, position: 2 }); const groupAfter = folderAfterTheMove({ path: group, levelTake, sourceRoot }); const theGroupGoes = (group === oldPath || group.startsWith(`${oldPath}/`)) && !placements.some((p) => `src/${p.target}`.startsWith(`${groupAfter}/`)); const groups = theGroupGoes ? shelvesOfTheMove({ placements, folderPaths }).map((shelf) => `src/${shelf}`) : [folderAfterTheMove({ path: group, levelTake, sourceRoot })]; const lines = []; const added = []; for (const target of targetsOf({ placements: moved })) { const folder = `src/${folderPaths.get(target) ?? target}`; for (const oneGroup of groups) { const proof = filesNamingTheFolderAfterTheMove({ placements: moved, target, folder: oneGroup, newSourceText, folderPaths, sourceRoot }); if (proof.length === 0) continue; const line = `names-group ${folder} ${oneGroup}`; const first = lines.length === 0; lines.push(line); if (first) continue; added.push({ line, usedBy: proof, stoodBefore: proof }); } } return { lines, added }; }
/// ```
pub fn names_group_of_a_folder_inside_the_moved_one(
    words: &[String],
    old_path: &str,
    source_folder: &str,
    placements: &[AllowFilePlacement],
    new_source_text: &OrderedStringMap<String>,
    folder_paths: &OrderedStringMap<String>,
    source_root: &str,
    level_take: bool,
) -> Result<Option<AllowLineAnswer>, SourceFolderMoveRefusalError> {
    let named: String = word_of(words, 1)?;
    let inside: &str = named.get(old_path.len() + 1..).unwrap_or_default();
    let prefix: String = format!("{source_folder}/{inside}/");
    let moved: Vec<AllowFilePlacement> = placements
        .iter()
        .filter(|placement| return placement.source.starts_with(&prefix))
        .cloned()
        .collect();
    if moved.is_empty() {
        return Ok(None);
    }
    let group: String = word_of(words, 2)?;
    let group_after: String = folder_after_the_move(&group, level_take, source_root);
    let group_prefix: String = format!("{group_after}/");
    let the_group_goes: bool = (group == old_path
        || group.starts_with(&format!("{old_path}/")))
        && !placements
            .iter()
            .any(|placement| return format!("src/{}", placement.target).starts_with(&group_prefix));
    let groups: Vec<String> = if the_group_goes {
        shelves_of_the_move(placements, folder_paths)
            .into_iter()
            .map(|shelf| return format!("src/{shelf}"))
            .collect()
    } else {
        vec![group_after]
    };
    let mut lines: Vec<String> = Vec::new();
    let mut added: Vec<AddedAllowLine> = Vec::new();
    for target in targets_of(&moved) {
        let folder: String = target_path_under_src(folder_paths, &target);
        for one_group in &groups {
            let proof: Vec<String> = files_naming_the_folder_after_the_move(
                &moved,
                &target,
                one_group,
                new_source_text,
                folder_paths,
                source_root,
            );
            if proof.is_empty() {
                continue;
            }
            let line: String = format!("names-group {folder} {one_group}");
            let first: bool = lines.is_empty();
            lines.push(line.clone());
            if first {
                continue;
            }
            added.push(AddedAllowLine {
                line,
                used_by: proof.clone(),
                stood_before: proof,
            });
        }
    }
    return Ok(Some(AllowLineAnswer { lines, added }));
}

/// The files of one target folder whose text after the move names a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function filesNamingTheFolderAfterTheMove(input) { const files = []; for (const placement of placements) { if (placement.targetFolder !== target) continue; const standing = `src/${placement.source}`; if (!textNamesFolder({ text: productionTextOf({ text: newSourceText.get(standing) ?? '', path: standing }), folder: folder.startsWith('src/') ? folder.slice(4) : folder, sourceRoot, sourcePaths: [...newSourceText.keys()], folderPaths })) continue; files.push(standing); } return files.toSorted(); }
/// ```
fn files_naming_the_folder_after_the_move(
    placements: &[AllowFilePlacement],
    target: &str,
    folder: &str,
    new_source_text: &OrderedStringMap<String>,
    folder_paths: &OrderedStringMap<String>,
    source_root: &str,
) -> Vec<String> {
    let mut files: Vec<String> = Vec::new();
    let source_paths: Vec<String> = new_source_text.keys().cloned().collect();
    let folder_arg: String = if folder.starts_with("src/") {
        folder[4..].to_string()
    } else {
        folder.to_string()
    };
    for placement in placements {
        if placement.target_folder != target {
            continue;
        }
        let standing: String = format!("src/{}", placement.source);
        let text: String = match new_source_text.get(&standing) {
            Some(found) => production_text_of(found, &standing),
            None => production_text_of("", &standing),
        };
        if !text_names_folder(
            &text,
            &folder_arg,
            source_root,
            &source_paths,
            folder_paths,
        ) {
            continue;
        }
        files.push(standing);
    }
    sort_code_units(&mut files);
    return files;
}
