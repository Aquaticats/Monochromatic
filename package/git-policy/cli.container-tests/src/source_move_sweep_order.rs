//! What:
//!  The `uses/` graph one sweep's order is read from and the bottom-first
//!  order itself.
//! Why:
//!  A folder's `uses/` links name the folders its code uses,
//!  so a folder comes after every folder it uses and before the folders that
//!  use it,
//!  while a loop on the walk's stack is left where the walk found it.
//!  Captured from `native-move-every-source-folder-the-order-the-sweep-takes.ts`.

/// Import the path helper the standing folder reader uses.
use crate::source_move_sweep_folders_standing::segments_of;
/// Import the folder entries reader.
use crate::source_move_sweep_paths::entries_under;
/// Import sorted maps and sets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Import paths for the `uses/` folders.
use std::path::Path;

/// The folders each source folder's `uses/` links name and its group folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function folderUses({ crateRoot, sourceRoot, folders }): Promise<ReadonlyMap<string, readonly string[]>>
/// ```
pub fn folder_uses(
    crate_root: &Path,
    source_root: &str,
    folders: &[String],
) -> Result<BTreeMap<String, Vec<String>>, std::io::Error> {
    // The shortest folder for each bare folder name a link names.
    let mut by_name: BTreeMap<String, String> = BTreeMap::new();
    for folder in folders {
        // The folder's own last segment.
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
    // The link names each folder's `uses/` folder holds.
    let mut link_names: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for folder in folders {
        // The folder's `uses/` path.
        let uses_path: std::path::PathBuf =
            crate_root.join("src").join(folder).join("uses");
        // The entries under that path, absent answering none.
        let names: Vec<String> = entries_under(&uses_path)?;
        let _old = link_names.insert(folder.clone(), names);
    }
    // The uses each folder has.
    let mut uses: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for folder in folders {
        // Every folder this folder names.
        let mut names: BTreeSet<String> = BTreeSet::new();
        if let Some(links) = link_names.get(folder) {
            for name in links {
                if let Some(used) = by_name.get(name) {
                    names.insert(used.clone());
                }
            }
        }
        // The folder path's segments.
        let segments: Vec<&str> = folder.split('/').collect();
        if segments.len() > 2 && segments[0] == source_root {
            // The group folder this folder stands under.
            let group: String = segments[..segments.len() - 1].join("/");
            if folders.contains(&group) {
                names.insert(group);
            }
        }
        let _removed = names.remove(folder);
        let _old = uses.insert(folder.clone(), names.into_iter().collect());
    }
    return Ok(uses);
}

/// The folders of one sweep in bottom-first order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function foldersBottomFirst({ folders, uses }): readonly string[]
/// ```
pub fn folders_bottom_first(
    folders: &[String],
    uses: &BTreeMap<String, Vec<String>>,
) -> Vec<String> {
    // Every folder sorted once before the walk.
    let mut sorted: Vec<String> = folders.to_vec();
    sorted.sort();
    // The order the walk takes, dependencies first.
    let mut order: Vec<String> = Vec::new();
    // The folders the walk has finished.
    let mut done: BTreeSet<String> = BTreeSet::new();
    // The folders the walk currently stands inside.
    let mut inside: BTreeSet<String> = BTreeSet::new();
    for folder in sorted {
        if done.contains(&folder) || inside.contains(&folder) {
            continue;
        }
        let _started = inside.insert(folder.clone());
        // One stack frame per folder: the folder and the next use index.
        let mut stack: Vec<(String, usize)> = vec![(folder, 0)];
        while let Some((current, index)) = stack.last().cloned() {
            // The uses of the current frame's folder.
            let empty: Vec<String> = Vec::new();
            let children: &Vec<String> = uses.get(&current).unwrap_or(&empty);
            if index < children.len() {
                // Advance the current frame before descending.
                if let Some(frame) = stack.last_mut() {
                    frame.1 = index + 1;
                }
                // The next used folder.
                let used: String = children[index].clone();
                if done.contains(&used) || inside.contains(&used) {
                    continue;
                }
                let _entered = inside.insert(used.clone());
                stack.push((used, 0));
                continue;
            }
            let _popped = stack.pop();
            let _left = inside.remove(&current);
            let _finished = done.insert(current.clone());
            order.push(current);
        }
    }
    return order;
}
