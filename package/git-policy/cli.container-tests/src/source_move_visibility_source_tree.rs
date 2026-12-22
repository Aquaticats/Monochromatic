//! What:
//!  The folders of one source root and the names one folder holds.
//! Why:
//!  The `uses/` link planner reads both the source folders that hold Rust files
//!  and the immediate entries of one link folder without following links.
//!  Captured from `foldersUnder` and `entryNamesOf` in
//!  `native-source-folder-move-the-links-of-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { foldersUnder, entryNamesOf } from './native-source-folder-move-the-links-of-a-move.ts';
//! ```

/// Build relative paths even when the crate's files are directly under `src`.
use crate::source_move_visibility_source_paths::under_source_root;
/// Import path types for the injected crate root and folder.
use std::path::Path;

/// Every folder under the crate's source root that holds source files,
/// including a group folder's own children,
/// in code-unit order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function foldersUnder({ crateRoot, sourceRoot }): Promise<string[]>
/// ```
pub fn folders_under(
    crate_root: &Path,
    source_root: &str,
) -> Result<Vec<String>, std::io::Error> {
    // The source root's own folder.
    let root: std::path::PathBuf = crate_root.join("src").join(source_root);
    // Each folder's path under `src/`.
    let mut folders: Vec<String> = Vec::new();
    for entry_result in std::fs::read_dir(&root)? {
        let entry = entry_result?;
        // The entry's type,
        // never following a link.
        let file_type = entry.file_type()?;
        if !file_type.is_dir() {
            continue;
        }
        // The entry's own name.
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // One folder of the source root.
        let path: std::path::PathBuf = root.join(&name);
        // What this folder holds.
        let mut children: Vec<(String, bool)> = Vec::new();
        let mut has_rust_file: bool = false;
        for child_result in std::fs::read_dir(&path)? {
            let child = child_result?;
            // The child's type without following a link.
            let child_type = child.file_type()?;
            // The child's own name.
            let child_name: String = child.file_name().to_string_lossy().into_owned();
            if child_type.is_file() && child_name.ends_with(".rs") {
                has_rust_file = true;
            }
            if child_type.is_dir() {
                children.push((child_name, true));
            } else {
                children.push((child_name, false));
            }
        }
        // A leading slash would discard the crate root on join and miss the reader's source text.
        let relative: String = under_source_root(source_root, &name);
        if has_rust_file {
            folders.push(relative.clone());
        }
        for (child_name, is_dir) in children {
            if is_dir {
                folders.push(format!("{relative}/{child_name}"));
            }
        }
    }
    folders.sort();
    return Ok(folders);
}

/// The immediate entry names one folder holds,
/// sorted and never read through a link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function entryNamesOf({ folder }): Promise<string[]>
/// ```
pub fn entry_names_of(folder: &Path) -> Result<Vec<String>, std::io::Error> {
    // The entry names found so far.
    let mut names: Vec<String> = Vec::new();
    for entry_result in std::fs::read_dir(folder)? {
        let entry = entry_result?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    return Ok(names);
}
