//! What:
//!  The path rewrites a line naming an item through an old index's re-exports needs.
//! Why:
//!  A folder whose files leave it reaches re-exported items through the target folder's index,
//!  and a split index names its re-exported items under its module path.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-reexports-of-the-old-indexes.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { reexportsForTheMovedIndexes } from './native-source-folder-move-the-reexports-of-the-old-indexes.ts';
//! ```

/// Import the module index re-export reader.
use crate::module_index_reexports::reexported_items_of;
/// Import the UTF-16 length helper.
use crate::module_index_text_units::utf16_len;
/// Import the crate-root re-export helpers.
use crate::source_move_index_crate_root_reexports::reexports_of_the_files_leaving;
/// Import the path helpers and file reader.
use crate::source_move_index_files_and_paths::{
    dirname,
    module_path_of_folder,
    read_text_or_missing,
};
/// Import the narrow records and refusal type.
use crate::source_move_index_types::{
    LeavingFiles,
    PathRewrite,
    SOURCE_PREFIX,
    SourceMoveIndexError,
};
/// What:
///  `FilePlacement` is one placed file's source,
///  target folder and module,
///  and `PlacementAnswer` is every placement of one read.
///  Their sibling the model's placement records hold the same facts after conversion.
/// Why:
///  the old indexes' re-exports are rewritten towards each placement's target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placements = answer.placements;
/// ```
use crate::source_placement::{
    FilePlacement,
    PlacementAnswer,
};
/// What:
///  `Path` is a borrowed filesystem path.
///  Its sibling `PathBuf` is owned and would outlive the call that built it.
/// Why:
///  the input holds the crate root as a borrowed path for the one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateRoot: string = '...';
/// ```
use std::path::Path;

/// The inputs of the moved indexes' re-exports.
pub struct ReexportsForTheMovedIndexesInput<'a> {
    /// The crate's root.
    pub crate_root: &'a Path,
    /// What placing the folder's files answered.
    pub answer: &'a PlacementAnswer,
    /// Every placed file,
    /// with the rule that placed it.
    pub placements: &'a [FilePlacement],
    /// The files the folder keeps,
    /// when every file does not leave.
    pub leaving_files: Option<&'a LeavingFiles>,
    /// The old folder's own name.
    pub old_folder: &'a str,
    /// The crate's source root under `src/`.
    pub source_root: &'a str,
}

/// One folder's module path from its path under `src/`.
fn folder_module_path(
    folder: &str,
    source_root: &str,
) -> String {
    let without_root: String = module_path_of_folder(folder, source_root);
    return without_root.split('/').collect::<Vec<&str>>().join("::");
}

/// Every rewrite a line naming an old index's re-exported item needs,
/// longest old path first.
pub fn reexports_for_the_moved_indexes(
    input: &ReexportsForTheMovedIndexesInput<'_>
) -> Result<Vec<PathRewrite>, SourceMoveIndexError> {
    // The rewrites found so far.
    let mut reexports: Vec<PathRewrite> = Vec::new();
    let leaves_folder: bool = match input.leaving_files {
        Some(found) => !found.the_folder_goes,
        None => false,
    };
    if leaves_folder && let Some(leaving) = input.leaving_files {
        let leaving_rewrites: Vec<PathRewrite> = reexports_of_the_files_leaving(
            input.crate_root,
            input.old_folder,
            leaving,
            input.placements,
        )?;
        reexports.extend(leaving_rewrites);
    }
    let whole_folder: bool = match input.leaving_files {
        Some(found) => found.the_folder_goes,
        None => true,
    };
    if whole_folder {
        for placement in input.placements {
            if !placement.target.ends_with("/mod.rs") {
                continue;
            }
            let stood_path: std::path::PathBuf =
                input.crate_root.join(SOURCE_PREFIX).join(&placement.source);
            let stood: String = match read_text_or_missing(&stood_path)? {
                Some(found) => found,
                None => continue,
            };
            let index_folder: String =
                folder_module_path(&dirname(&placement.source), input.source_root);
            let target_folder: String =
                folder_module_path(&dirname(&placement.target), input.source_root);
            for item in reexported_items_of(&stood) {
                for reexported in &item.names {
                    reexports.push(PathRewrite {
                        from: format!("{index_folder}::{reexported}"),
                        to: format!("{target_folder}::{reexported}"),
                        a_whole_path: None,
                        a_list_of_every_target_folder: None,
                    });
                }
            }
            reexports.push(PathRewrite {
                from: format!("crate::{index_folder}::"),
                to: format!("crate::{target_folder}::"),
                a_whole_path: None,
                a_list_of_every_target_folder: None,
            });
            reexports.push(PathRewrite {
                from: format!("{index_folder}::"),
                to: format!("{target_folder}::"),
                a_whole_path: None,
                a_list_of_every_target_folder: None,
            });
        }
        for split in &input.answer.split_indexes {
            let index_folder: String =
                folder_module_path(&dirname(&split.source), input.source_root);
            for reexported in &split.reexported_names {
                reexports.push(PathRewrite {
                    from: format!("{index_folder}::{reexported}"),
                    to: format!("{}::{reexported}", split.module_path),
                    a_whole_path: None,
                    a_list_of_every_target_folder: None,
                });
            }
        }
        reexports.sort_by(|left, right| {
            return utf16_len(&right.from).cmp(&utf16_len(&left.from));
        });
    }
    return Ok(reexports);
}
