//! What:
//!  Find folders of a walked tree without searching the whole tree for each of them.
//! Why:
//!  A worktree holds more than a million entries,
//!  and the comparison with a fresh copy asks for hundreds of its folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { foldersByInode, folderAndEverythingBelow };
//! ```

use super::add_proof_origin_tree_walk::TreeEntry;
use std::collections::BTreeMap;

/// What:
///  Every folder of a walked tree,
///  found by its inode number.
///  `BTreeMap<u64, Vec<&Vec<u8>>>` maps one inode to the paths that carry it,
///  and each path is lent (`&`) by the walked tree instead of copied.
/// Why:
///  A worktree holds more than a million entries and its trash names hundreds of folders,
///  so searching the whole tree for each of them took half a minute;
///  this looks at every entry once.
///  A `Vec` keeps every path of an inode,
///  because the caller refuses an identity that two folders carry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folders = Map.groupBy([...entries].filter(([, entry]) => entry.isDir), ([, entry]) => entry.identity.inode);
/// ```
pub(super) fn folders_by_inode(
    entries: &BTreeMap<Vec<u8>, TreeEntry>
) -> BTreeMap<u64, Vec<&Vec<u8>>> {
    let mut folders: BTreeMap<u64, Vec<&Vec<u8>>> = BTreeMap::new();
    for (path, entry) in entries {
        if entry.is_dir {
            folders.entry(entry.identity.inode).or_default().push(path);
        }
    }
    return folders;
}

/// What:
///  One folder of a walked tree and everything below it,
///  in the order of the tree.
///  `'a` says the result borrows from `entries` and cannot outlive it.
/// Why:
///  The tree is sorted by path,
///  so what lies below a folder stands in one piece and nothing else has to be looked at.
/// Gotcha:
///  That piece begins at `folder/` and not at `folder`:
///  `folder-two` sorts between the two,
///  because `-` comes before `/`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const below = sorted.filter(([path]) => path === folder || path.startsWith(folder + '/'));
/// ```
pub(super) fn folder_and_everything_below<'a>(
    entries: &'a BTreeMap<Vec<u8>, TreeEntry>,
    folder: &[u8],
) -> Vec<(&'a Vec<u8>, &'a TreeEntry)> {
    let mut found: Vec<(&'a Vec<u8>, &'a TreeEntry)> = Vec::new();
    if let Some(own) = entries.get_key_value(folder) {
        found.push(own);
    }
    let mut prefix: Vec<u8> = folder.to_vec();
    prefix.push(b'/');
    for (path, entry) in entries.range(prefix.clone()..) {
        if !path.starts_with(prefix.as_slice()) {
            break;
        }
        found.push((path, entry));
    }
    return found;
}
