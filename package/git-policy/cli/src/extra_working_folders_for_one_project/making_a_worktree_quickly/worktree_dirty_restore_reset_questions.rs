//! What:
//!  The question the dirty restore asks of the index before its reset:
//!  whether it carries a flag or an extension the reset would change.
//! Why:
//!  The restore may leave `git read-tree --reset -u` out when the copy already holds the commit's tree,
//!  but only when the reset would write nothing and would leave the same index:
//!  a marked entry or a resolve-undo record is dropped or renewed by the reset,
//!  and the cache tree is rebuilt when it is absent or has no valid part.
//!  Any other index state,
//!  failed question or tracked difference the stage's status names runs the reset and the whole proof.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const forced = theIndexForcesTheReset(index, hashLength, stored, indexed);
//! ```

use crate::reading_what_git_saved_on_disk::reading_saved_commits_and_files::index_entries::IndexEntry;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::cache_tree_extension::CacheTree;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::subvolume_index_bytes::walk_entries;
use crate::reading_what_git_saved_on_disk::reading_and_writing_the_index_file_of_git::the_whole_index_in_memory::parse_full_index;
use crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::{
    ASSUME_VALID,
    StatEntry,
};

/// What:
///  Whether an entry carries a flag the reset would change or the index an extension the reset would drop or renew.
/// Why:
///  The reset leaves an assume-unchanged or skip-worktree entry in place but drops intent-to-add and unmerged entries,
///  drops a resolve-undo record and rebuilds an absent or wholly outdated cache tree;
///  the reset runs whenever an entry would not come out as it stands.
///  A cache tree outdated in part does not count:
///  a commit or a merge in the main checkout leaves one nearly always,
///  and Git computes those parts again at its next write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theIndexForcesTheReset(index: Uint8Array, hashLength: number, stored: StatEntry[], indexed: IndexEntry[]): boolean;
/// ```
pub(super) fn the_index_forces_the_reset(
    index: &[u8],
    hash_length: usize,
    stored: &[StatEntry],
    indexed: &[IndexEntry],
) -> bool {
    for entry in stored {
        if entry.flags & ASSUME_VALID != 0 {
            return true;
        }
    }
    for entry in indexed {
        if entry.stage != 0 || entry.extended != 0 {
            return true;
        }
    }
    let Some((_entries, at_entries_end)) = walk_entries(index, hash_length) else {
        return true;
    };
    let Some(limit) = index.len().checked_sub(hash_length) else {
        return true;
    };
    let mut at: usize = at_entries_end;
    let mut cache_trees: usize = 0;
    while at < limit {
        let Some(signature) = index.get(at..at + 4) else {
            return true;
        };
        let Some(size_bytes) = index.get(at + 4..at + 8) else {
            return true;
        };
        let Ok(size_array) = <[u8; 4]>::try_from(size_bytes) else {
            return true;
        };
        let Ok(size) = usize::try_from(u32::from_be_bytes(size_array)) else {
            return true;
        };
        let Some(with_header) = at.checked_add(8) else {
            return true;
        };
        let Some(finish) = with_header.checked_add(size) else {
            return true;
        };
        if finish > limit {
            return true;
        }
        if signature != b"TREE" {
            return true;
        }
        cache_trees += 1;
        at = finish;
    }
    if at != limit || cache_trees != 1 {
        return true;
    }
    let Some(full) = parse_full_index(index, hash_length) else {
        return true;
    };
    let Some(tree) = full.cache_tree.as_ref() else {
        return true;
    };
    let mut pending: Vec<&CacheTree> = vec![tree];
    while let Some(node) = pending.pop() {
        // What: one valid part answers for the whole cache tree.
        // Why:  every commit and merge outdates the folders above the paths it touched, Git computes those again at its
        //       next write, and no entry depends on them; only a cache tree without a valid part is worth the reset.
        if node.entry_count >= 0 {
            return node.id.len() != hash_length;
        }
        for (_name, child) in &node.subtrees {
            pending.push(child);
        }
    }
    return true;
}
