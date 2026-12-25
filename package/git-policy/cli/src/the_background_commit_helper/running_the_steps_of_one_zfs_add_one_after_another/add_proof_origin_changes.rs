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
    let clean_removes: Vec<Vec<u8>> = read_clean_removes(home, slot, nonce)?;
    let fresh: BTreeMap<Vec<u8>, TreeEntry> = entries_of(fresh_root)?;
    let current: BTreeMap<Vec<u8>, TreeEntry> = entries_of(clone_root)?;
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
        clean_removes: clean_removes.as_slice(),
    };
    return compare_walked_trees(trees, kept);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_origin_changes_tests.rs"]
mod tests;
