//! What:
//! Whether the folder record already has a living entry for a folder a manager install names as its scope.
//! Why:
//! A record copied into a new worktree names the checkout it came from,
//! and the copy is carried untouched rather than judged by the worktree's own run;
//! deciding that without reading any other folder's files keeps an idle install off them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // installed-folders/a-folder-the-record-lists.ts
//! export function theRecordListsThisFolder(stateDir: string, folder: string): boolean
//! ```

/// Imports the path types of the folder and the state directory.
use std::path::Path;

/// Imports the records that build an entry's file path and find a folder's physical spelling.
use super::{
    entry_file_in,
    installed_folders_root,
    physical_folder_path,
};

/// What:
/// Whether `folder` exists and the folder record has an entry file for it.
/// Why:
/// An entry's tools snapshot is not needed here,
/// only whether this run would treat the folder as another recorded folder whose lock and record it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRecordListsThisFolder(stateDir, folder) {
///   if (!isDirectory(folder)) return false;
///   const root = installedFoldersRoot(stateDir);
///   return isFile(entryFileIn(root, folder)) || isFile(entryFileIn(root, physicalFolderPath(folder)));
/// }
/// ```
pub(in crate::toolchain) fn the_record_lists_this_folder(
    state_dir: &Path,
    folder: &Path,
) -> bool {
    if !folder.is_dir() {
        return false;
    }
    let root = installed_folders_root(state_dir);
    if entry_file_in(&root, folder).is_file() {
        return true;
    }
    let physical = physical_folder_path(folder);
    return entry_file_in(&root, &physical).is_file();
}
