//! What:
//!  The folders standing under the crate's source root with Rust files in
//!  them,
//!  the data keys resolved against that list,
//!  and the folders a file-keyed sweep reads.
//! Why:
//!  A data key is a path under `src/` of the tree the data was written for,
//!  while a move that took the source root's own level left the folder one
//!  level up.
//!  Captured from `native-move-every-source-folder-the-folders-standing-under-the-source-root.ts`
//!  and `native-move-source-file-the-folders-a-sweep-reads.ts`.

/// Import the path-prefix helper already in this crate.
use crate::source_placement_the_path_a_placed_file_takes::under_source_root;
/// Import the recursive file walk already in this crate.
use crate::source_placement_reading_the_source_tree::source_tree_files;
/// Import sorted sets for the folder lists.
use std::collections::BTreeSet;
/// Import filesystem reading for folder listings.
use std::fs;
/// Import paths for the fixture roots.
use std::path::{
    Path,
    PathBuf,
};

/// What resolving data keys against standing folders answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { readonly folders: readonly string[]; readonly missing: readonly string[] }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedSourceFolders {
    /// The folders found,
    /// each once and sorted.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// result.folders
    /// ```
    pub folders: Vec<String>,
    /// The data keys this tree holds no folder for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// result.missing
    /// ```
    pub missing: Vec<String>,
}

/// Whether one folder's entries hold a Rust file of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdsRust({ entries }): boolean { return entries.some((entry) => entry.isFile() && entry.name.endsWith('.rs')); }
/// ```
fn holds_rust(entries: &[fs::DirEntry]) -> bool {
    for entry in entries {
        // The entry's own type without following a symbolic link.
        let file_type: Option<fs::FileType> = entry.file_type().ok();
        // Whether the entry is a regular file whose name ends in `.rs`.
        let is_rust: bool = file_type.is_some_and(|found| {
            if !found.is_file() {
                return false;
            }
            return entry.file_name().to_string_lossy().ends_with(".rs");
        });
        if is_rust {
            return true;
        }
    }
    return false;
}

/// Read one folder's entries as the directory listing it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await readdir(folder, { withFileTypes: true })
/// ```
fn entries_of(folder: &Path) -> Result<Vec<fs::DirEntry>, std::io::Error> {
    // The entries found so far.
    let mut entries: Vec<fs::DirEntry> = Vec::new();
    for entry_result in fs::read_dir(folder)? {
        entries.push(entry_result?);
    }
    return Ok(entries);
}

/// Every folder standing under the source root that holds Rust files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function foldersStanding({ crateRoot, sourceRoot }): Promise<readonly string[]>
/// ```
pub fn folders_standing(
    crate_root: &Path,
    source_root: &str,
) -> Result<Vec<String>, std::io::Error> {
    // The source root's own folder.
    let root: PathBuf = crate_root.join("src").join(source_root);
    // The root's own folder entries.
    let root_entries: Vec<fs::DirEntry> = entries_of(&root)?;
    // Each folder found at either level.
    let mut folders: BTreeSet<String> = BTreeSet::new();
    for entry in &root_entries {
        if !entry.file_type()?.is_dir() {
            continue;
        }
        // The first level folder's name.
        let entry_name: String = entry.file_name().to_string_lossy().into_owned();
        // The first level folder's path.
        let entry_folder: PathBuf = root.join(&entry_name);
        // The first level folder's entries.
        let children: Vec<fs::DirEntry> = entries_of(&entry_folder)?;
        if holds_rust(&children) {
            folders.insert(under_source_root(source_root, &entry_name));
        }
        for child in &children {
            if !child.file_type()?.is_dir() {
                continue;
            }
            // The second level folder's name.
            let child_name: String = child.file_name().to_string_lossy().into_owned();
            // The second level folder's entries.
            let inside: Vec<fs::DirEntry> =
                entries_of(&entry_folder.join(&child_name))?;
            if holds_rust(&inside) {
                // The second level folder's path.
                let path: String = format!("{entry_name}/{child_name}");
                folders.insert(under_source_root(source_root, &path));
            }
        }
    }
    return Ok(folders.into_iter().collect());
}

/// Every folder directly under the source root that holds Rust a placement names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function foldersHoldingPlacedRust({ crateRoot, sourceRoot, placements }): Promise<readonly string[]>
/// ```
pub fn folders_holding_placed_rust<T>(
    crate_root: &Path,
    source_root: &str,
    placements: &std::collections::BTreeMap<String, T>,
) -> Result<Vec<String>, std::io::Error> {
    // The source root's own folder.
    let root: PathBuf = crate_root.join("src").join(source_root);
    // The root's own folder entries.
    let root_entries: Vec<fs::DirEntry> = entries_of(&root)?;
    // Each folder found holding one placed module.
    let mut found: BTreeSet<String> = BTreeSet::new();
    for entry in &root_entries {
        if !entry.file_type()?.is_dir() {
            continue;
        }
        // The folder's own name.
        let entry_name: String = entry.file_name().to_string_lossy().into_owned();
        // The folder's own entries.
        let children: Vec<fs::DirEntry> = entries_of(&root.join(&entry_name))?;
        // Whether any Rust file's module is a configured placement.
        let mut placed: bool = false;
        for child in &children {
            if !child.file_type()?.is_file() {
                continue;
            }
            // The entry's name.
            let child_name: String = child.file_name().to_string_lossy().into_owned();
            if let Some(module) = child_name.strip_suffix(".rs")
                && placements.contains_key(module)
            {
                placed = true;
                break;
            }
        }
        if placed {
            found.insert(under_source_root(source_root, &entry_name));
        }
    }
    return Ok(found.into_iter().collect());
}

/// The folders a data key names in this tree and the keys no folder answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolvedSourceFolders({ keys, standing }): { folders: readonly string[]; missing: readonly string[] }
/// ```
pub fn resolved_source_folders(
    keys: &[String],
    standing: &[String],
) -> ResolvedSourceFolders {
    // The shortest standing folder for each bare folder name.
    let mut by_name: std::collections::BTreeMap<String, String> =
        std::collections::BTreeMap::new();
    for folder in standing {
        // The folder's own last path segment.
        let name: String = folder
            .rsplit('/')
            .next()
            .unwrap_or(folder.as_str())
            .to_string();
        match by_name.get(&name) {
            None => {
                let _old = by_name.insert(name, folder.clone());
            }
            Some(known) => {
                if segments_of(folder) < segments_of(known) {
                    let _old = by_name.insert(name, folder.clone());
                }
            }
        }
    }
    // Each folder this list answers.
    let mut folders: Vec<String> = Vec::new();
    // Each data key no folder answers.
    let mut missing: Vec<String> = Vec::new();
    for key in keys {
        // The last segment the key names.
        let name: String = key
            .rsplit('/')
            .next()
            .unwrap_or(key.as_str())
            .to_string();
        // The folder answering the key, when the tree holds one.
        let found: Option<String> = if standing.contains(key) {
            Some(key.clone())
        } else {
            by_name.get(&name).cloned()
        };
        match found {
            None => missing.push(key.clone()),
            Some(folder) => {
                if !folders.contains(&folder) {
                    folders.push(folder);
                }
            }
        }
    }
    folders.sort();
    return ResolvedSourceFolders {
        folders,
        missing,
    };
}

/// How many segments one folder path holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function segmentsOf({ path }): number { return path.split('/').length; }
/// ```
pub fn segments_of(path: &str) -> usize {
    return path.split('/').count();
}

/// Every folder under the source root that holds a Rust file,
/// in code unit order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function foldersThatHoldRust({ root, sourceRoot }): Promise<readonly string[]>
/// ```
pub fn folders_that_hold_rust(
    root: &Path,
    source_root: &str,
) -> Result<Vec<String>, std::io::Error> {
    // The `src` folder the relative folder paths start at.
    let src: PathBuf = root.join("src");
    // The source root folder.
    let source_path: PathBuf = src.join(source_root);
    // Every file below the source root.
    let paths: Vec<PathBuf> = source_tree_files(&source_path)?;
    // Each folder holding at least one Rust file.
    let mut folders: BTreeSet<String> = BTreeSet::new();
    for path in paths {
        // The file's name text.
        let path_text: String = path.to_string_lossy().into_owned();
        if !path_text.ends_with(".rs") {
            continue;
        }
        // The folder the file stands in.
        let parent: Option<&Path> = path.parent();
        let folder_path: &Path = match parent {
            Some(found) => found,
            None => continue,
        };
        // The folder's path relative to `src`.
        let folder: String = match folder_path.strip_prefix(&src) {
            Ok(found) => found.to_string_lossy().replace('\\', "/"),
            Err(_error) => continue,
        };
        if folder == source_root || folder.is_empty() || folder == "." {
            continue;
        }
        folders.insert(folder);
    }
    return Ok(folders.into_iter().collect());
}
