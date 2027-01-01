//! What:
//! The tracked folders of one checkout and the folder children the tracked list names for them.
//! Why:
//! A folder whose filesystem link count equals its tracked child folders plus the two links of a folder
//! has no untracked child folder,
//! so the walk needs not open it.
//! A tracked folder can hold an untracked `node_modules`,
//! and then its link count is larger.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type FoldersTheWalkCanSkip = { children: Map<string, string[]> };
//! ```

/// Imports `BTreeMap` and `BTreeSet` for sorted maps and sorted path sets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// Imports the helper that takes the folder part of a relative path.
use super::shared::parent_bytes;

/// What:
/// The tracked folders and their immediate tracked child folders.
/// Why:
/// The walk needs the child folders of a tracked folder both to compare with the link count
/// and to continue into them without opening the parent.
pub(super) struct FoldersTheWalkCanSkip {
    /// The immediate tracked child folders of each tracked folder,
    /// as complete relative paths.
    children: BTreeMap<Vec<u8>, Vec<Vec<u8>>>,
}

/// What:
/// The tracked folder map and the two questions the walk asks it.
/// Why:
/// One value carries every tracked folder and its immediate tracked children through the walk.
impl FoldersTheWalkCanSkip {
    /// What:
    /// Collects every folder above a tracked path and its immediate tracked child folders.
    /// Why:
    /// A tracked path names every folder the walk must still visit inside a folder it skips.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const folders = new Set<string>(['']);
    /// for (const path of tracked) { add every prefix folder before the last component; }
    /// const children = map folder -> immediate child folders;
    /// ```
    pub(super) fn from_tracked(tracked: &[Vec<u8>]) -> FoldersTheWalkCanSkip {
        let mut folders: BTreeSet<Vec<u8>> = BTreeSet::new();
        folders.insert(Vec::new());
        for relative in tracked {
            let parts: Vec<&[u8]> = relative.split(is_slash).collect();
            let Some((_file, ancestors)) = parts.split_last() else {
                continue;
            };
            let mut folder: Vec<u8> = Vec::new();
            for part in ancestors {
                if !folder.is_empty() {
                    folder.push(b'/');
                }
                folder.extend_from_slice(part);
                folders.insert(folder.clone());
            }
        }
        let mut children: BTreeMap<Vec<u8>, Vec<Vec<u8>>> = BTreeMap::new();
        for folder in &folders {
            if folder.is_empty() {
                continue;
            }
            let parent: Vec<u8> = parent_bytes(folder.as_slice()).to_vec();
            children.entry(parent).or_default().push(folder.clone());
        }
        return FoldersTheWalkCanSkip {
            children,
        };
    }

    /// What:
    /// The immediate tracked child folders of one folder,
    /// or an empty slice when the folder holds no tracked path.
    /// Why:
    /// An untracked folder has no tracked child folders,
    /// and a tracked one continues into these
    /// when it is skipped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// children.get(folder) ?? []
    /// ```
    pub(super) fn children_of(
        &self,
        relative: &[u8],
    ) -> &[Vec<u8>] {
        return self.children.get(relative).map_or(&[], Vec::as_slice);
    }

    /// What:
    /// Whether a folder's link count names exactly the tracked child folders and no untracked folder.
    /// Why:
    /// The walk can skip opening such a folder because no untracked subfolder can lie in it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// facts.nlink === 2 + this.childrenOf(folder).length
    /// ```
    pub(super) fn has_no_untracked_directories(
        &self,
        relative: &[u8],
        nlink: u64,
    ) -> bool {
        return nlink == 2 + self.children_of(relative).len() as u64;
    }
}

/// What:
/// Whether one byte is the slash separating path components.
/// Why:
/// The tracked paths split on this one predicate.
fn is_slash(byte: &u8) -> bool {
    return *byte == b'/';
}
