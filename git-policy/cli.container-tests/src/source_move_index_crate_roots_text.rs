//! What:
//!  The crate root's own text after a move,
//!  whether the whole folder goes or some files leave it.
//! Why:
//!  A whole-folder move hands the folder's declaration to its shelf,
//!  while a move of some files declares only the levels that land at folders the tree does not already hold.
//!  Captured from `package/git-policy/cli/bin/native-source-folder-move-the-crate-roots-text-of-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { theCrateRootsTextOf } from './native-source-folder-move-the-crate-roots-text-of-a-move.ts';
//! ```

/// Import the crate-root declaren and replacer.
use crate::source_move_index_crate_root::{
    crate_root_declaring,
    crate_root_text,
};
/// Import the path helpers and path-kind reader.
use crate::source_move_index_files_and_paths::{
    PathKind,
    dirname,
    path_kind_of,
};
/// Import the narrow records and refusal type.
use crate::source_move_index_types::{
    LeavingFiles,
    SourceMoveIndexError,
};
/// What:
///  `FilePlacement` is one placed file's source,
///  target folder and module.
///  Its sibling `PlacementAnswer` holds every placement of one read.
/// Why:
///  the crate root's text is rewritten for each placement the move makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const placement: FilePlacement = answer.placements[0];
/// ```
use crate::source_placement::FilePlacement;
/// What:
///  `TheGroupOfEachTargetFolder` is the recorded group of every target folder a move writes to.
///  Its sibling `FilePlacement` carries one file's shelf rather than each folder's group.
/// Why:
///  a level the move declares gets its doc sentence from that group record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const group: TheGroupOfEachTargetFolder = { ... };
/// ```
use crate::source_placement_group_record::TheGroupOfEachTargetFolder;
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

/// The inputs of the crate root's text after a move.
pub struct TheCrateRootsTextOfInput<'a> {
    /// The crate root's own text.
    pub text: &'a str,
    /// The crate's root,
    /// whose files the move reads.
    pub crate_root: &'a Path,
    /// The old folder's name.
    pub old_folder: &'a str,
    /// The placements the move writes.
    pub placements: &'a [FilePlacement],
    /// The group record each target folder belongs to.
    pub group: &'a TheGroupOfEachTargetFolder,
    /// Whether the move carries the folder away.
    pub the_folder_goes: bool,
    /// The files a move of some files leaves standing,
    /// when the move leaves the folder.
    pub leaving_files: Option<&'a LeavingFiles>,
}

/// The crate root's text after a move.
pub fn the_crate_roots_text_of(
    input: &TheCrateRootsTextOfInput<'_>
) -> Result<String, SourceMoveIndexError> {
    if input.the_folder_goes {
        return Ok(crate_root_text(
            input.text,
            input.old_folder,
            input.placements,
            input.group,
        ));
    }
    // Which placements leave a target folder the tree does not already hold.
    let mut declaring: Vec<FilePlacement> = Vec::new();
    for placement in input.placements {
        let leaving: &LeavingFiles = match input.leaving_files {
            Some(found) => found,
            None => continue,
        };
        if !leaving.sources.contains(&placement.source) {
            continue;
        }
        // The folder the placement's target lands in.
        let target_folder: std::path::PathBuf = input
            .crate_root
            .join("src")
            .join(dirname(&placement.target));
        let kind: PathKind = path_kind_of(&target_folder)?;
        if kind != PathKind::Folder {
            declaring.push(placement.clone());
        }
    }
    return Ok(crate_root_declaring(input.text, &declaring, input.group));
}
