//! What:
//!  Walking a mounted clone and a fresh clone of the same origin snapshot for the recovery comparison.
//! Why:
//!  A person's work may be written at any moment after the mount,
//!  so a rollback accepts only differences the add's own records explain.
//!  The walk follows no link and never runs Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const differs = compareCloneWithFreshCopy(cloneRoot, freshRoot, home, slot, nonce);
//! ```

use super::add_proof_kept_path::KeptPathFact;
use super::add_proof_origin_compare_entries::{
    WalkedTrees,
    compare_walked_trees,
};
use super::add_proof_origin_records::{
    LeftOutChanges,
    read_left_out_changes,
};
use super::add_proof_clean_removes_record::read_clean_removes;
use super::add_proof_origin_restore_records::{
    RestoreChanges,
    read_restore_changes,
};
use super::add_proof_origin_tree_walk::{
    TreeEntry,
    entries_of,
    root_entry,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::collections::BTreeMap;
use std::path::Path;

/// What:
///  Compare a mounted clone with a fresh clone of the same origin snapshot,
///  accepting only the differences the add's records explain.
/// Why:
///  Any other difference belongs to a person and the tree is kept.
///
/// # Errors
/// A record or a tree cannot be read,
/// or an unexplained difference exists.
#[cfg(test)]
pub(crate) fn compare_a_clone_with_a_fresh_copy(
    clone_root: &Path,
    fresh_root: &Path,
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Result<(), String> {
    let mut kept: Option<KeptPathFact> = None;
    return compare_and_keep_path(clone_root, fresh_root, home, slot, nonce, &mut kept);
}

/// What:
///  Take out of the fresh copy each path the clean was about to remove and the clone no longer holds,
///  with everything below it.
/// Why:
///  The wrapper removed it itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveAsideWhatTheCleanRemoved(fresh: Map<Buffer, Entry>, current: Map<Buffer, Entry>, removed: Buffer[]): void;
/// ```
fn leave_aside_what_the_clean_removed(
    fresh: &mut BTreeMap<Vec<u8>, TreeEntry>,
    current: &BTreeMap<Vec<u8>, TreeEntry>,
    removed: &[Vec<u8>],
) {
    for path in removed {
        // `contains_key` asks the map whether the clone holds the path.
        if current.contains_key(path.as_slice()) {
            continue;
        }
        // What: `split_off` cuts a sorted map in two at a key; `append` puts a part back.
        //  Paths below `a` all start `a/` and end before `a0`, the byte after `/`.
        // Why:  One cut takes the whole folder, without walking the map once for each removed path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const key of fresh.keys()) if (key === path || key.startsWith(path + '/')) fresh.delete(key);
        // ```
        fresh.remove(path.as_slice());
        let mut first_below: Vec<u8> = path.clone();
        first_below.push(b'/');
        let mut first_after: Vec<u8> = path.clone();
        first_after.push(b'/' + 1);
        let mut below: BTreeMap<Vec<u8>, TreeEntry> = fresh.split_off(first_below.as_slice());
        let mut after: BTreeMap<Vec<u8>, TreeEntry> = below.split_off(first_after.as_slice());
        fresh.append(&mut after);
    }
}

/// Compare the two trees and answer the path that kept the tree when one path did.
pub(super) fn compare_and_keep_path(
    clone_root: &Path,
    fresh_root: &Path,
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    kept: &mut Option<KeptPathFact>,
) -> Result<(), String> {
    let left_out: Option<LeftOutChanges> = read_left_out_changes(home, slot, nonce)?;
    let restore: Option<RestoreChanges> = read_restore_changes(home, slot, nonce)?;
    let mut fresh: BTreeMap<Vec<u8>, TreeEntry> = entries_of(fresh_root)?;
    let current: BTreeMap<Vec<u8>, TreeEntry> = entries_of(clone_root)?;
    // What the add's own clean removed from the clone is no difference. A path it named that still stands, or
    //  stands again, is compared like every other.
    leave_aside_what_the_clean_removed(
        &mut fresh,
        &current,
        read_clean_removes(home, slot, nonce)?.as_slice(),
    );
    let fresh_root_entry: TreeEntry = root_entry(fresh_root)?;
    let current_root_entry: TreeEntry = root_entry(clone_root)?;
    let trees = WalkedTrees {
        clone_root,
        fresh: &fresh,
        current: &current,
        fresh_root_entry: &fresh_root_entry,
        current_root_entry: &current_root_entry,
        left_out: left_out.as_ref(),
        restore: restore.as_ref(),
    };
    return compare_walked_trees(trees, kept);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_origin_changes_tests.rs"]
mod tests;
