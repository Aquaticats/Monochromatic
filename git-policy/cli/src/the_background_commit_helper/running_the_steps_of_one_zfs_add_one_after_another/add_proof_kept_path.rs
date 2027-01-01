//! What:
//!  The record of the one path that kept a mounted tree,
//!  and the shortcut that keeps it again without the pool or a second clone.
//! Why:
//!  A forwarded command runs recovery before Git,
//!  so a kept tree would pay a pool sync,
//!  a clone,
//!  a mount and two walks on every later command.
//!  As long as the recorded path still differs with the same facts,
//!  the tree is kept at once.
//!  The shortcut only ever keeps,
//!  never removes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = readKeptPath(home, slot, nonce);
//! if (kept && keptPathStillDiffers(cloneRoot, kept)) return 'kept';
//! ```

use super::add_proof_origin_tree_walk::entry_of_path;
use super::add_proof_unanswered::{
    receipts_for_this_thread,
    remove_unanswered_proof,
    unanswered_proof_shortcut,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::{
    bytes_as_hexadecimal,
    hexadecimal_as_bytes,
};
use std::path::{
    Path,
    PathBuf,
};

/// The most bytes one kept-path record may take.
const KEPT_PATH_LIMIT: u64 = 64 * 1024;

/// One path in the clone and the facts that kept the tree there,
/// or its absence when the path was missing from the clone.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct KeptPathFact {
    /// The path below the clone root,
    /// `/` separated.
    pub(crate) path: Vec<u8>,
    /// The entry's facts,
    /// or nothing when the clone had no entry at that path.
    pub(crate) facts: Option<Vec<u8>>,
}

/// The record name of one slot's kept path.
pub(crate) fn kept_path_name(slot: &str) -> String {
    return crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::kept_path_name(slot);
}

/// Write the path and facts that kept a tree.
pub(crate) fn publish_kept_path(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    kept: &KeptPathFact,
) -> Result<(), String> {
    let facts: String = match kept.facts.as_deref() {
        Some(bytes) => bytes_as_hexadecimal(bytes),
        None => String::from("-"),
    };
    let text: String = format!(
        "nonce={}\npath={}\nfacts={facts}\n",
        nonce.as_str(),
        bytes_as_hexadecimal(kept.path.as_slice())
    );
    remove_unanswered_proof(home, slot);
    let path: PathBuf = home.join(kept_path_name(slot));
    if let Err(error) = replace_private_file(path.as_path(), text.as_bytes()) {
        return Err(format!(
            "the kept-path record {} cannot be written ({error})",
            path.display()
        ));
    }
    return Ok(());
}

/// Read this add's kept-path record,
/// or nothing when it is missing,
/// belongs to another add or is damaged.
pub(crate) fn read_kept_path(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Option<KeptPathFact> {
    let path: PathBuf = home.join(kept_path_name(slot));
    let bytes: Vec<u8> = read_regular_file(path.as_path(), KEPT_PATH_LIMIT).ok()?;
    let text: String = String::from_utf8(bytes).ok()?;
    let mut record_nonce: Option<String> = None;
    let mut recorded_path: Option<Vec<u8>> = None;
    let mut recorded_facts: Option<Option<Vec<u8>>> = None;
    for line in text.lines() {
        let (key, value) = line.split_once('=')?;
        match key {
            "nonce" => record_nonce = Some(String::from(value)),
            "path" => recorded_path = hexadecimal_as_bytes(value),
            "facts" => {
                if value == "-" {
                    recorded_facts = Some(None);
                } else {
                    recorded_facts = Some(Some(hexadecimal_as_bytes(value)?));
                }
            }
            _other => return None,
        }
    }
    if record_nonce.as_deref() != Some(nonce.as_str()) {
        return None;
    }
    let facts: Option<Vec<u8>> = recorded_facts?;
    return Some(KeptPathFact {
        path: recorded_path?,
        facts,
    });
}

/// Remove one slot's kept-path record and any unanswered-proof record beside it.
pub(crate) fn remove_kept_path(
    home: &Path,
    slot: &str,
) {
    let path: PathBuf = home.join(kept_path_name(slot));
    let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
    remove_unanswered_proof(home, slot);
}

/// Whether the kept path still differs in the same way in the clone now.
pub(crate) fn kept_path_still_differs(
    clone_root: &Path,
    kept: &KeptPathFact,
) -> Result<bool, String> {
    let current = entry_of_path(clone_root, kept.path.as_slice())?;
    return match kept.facts.as_deref() {
        None => Ok(current.is_none()),
        Some(recorded) => match current {
            Some(entry) => Ok(entry.facts == recorded),
            None => Ok(false),
        },
    };
}

/// What:
///  Keep the tree at once when the recorded path still differs in the same way.
/// Why:
///  The shortcut runs before any sync,
///  clone or walk,
///  and only ever keeps the tree;
///  a path that changed is left to the full proof.
pub(crate) fn kept_tree_shortcut(
    clone_root: &Path,
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Option<String> {
    return kept_tree_shortcut_with_receipts(
        clone_root,
        home,
        slot,
        nonce,
        &receipts_for_this_thread(),
    );
}

/// What:
///  Keep the tree at once from either record the proof left,
///  reading the receipts a caller names.
/// Why:
///  A control hands in a fixture receipt folder without touching `/run`,
///  and an unanswered proof answers until a receipt shows the handler works again,
///  also when the fill record is missing and the comparison would always run.
pub(crate) fn kept_tree_shortcut_with_receipts(
    clone_root: &Path,
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    receipts: &ReceiptsFolder,
) -> Option<String> {
    if let Some(reason) = unanswered_proof_shortcut(home, slot, nonce, clone_root, receipts) {
        return Some(reason);
    }
    if read_unanswered_proof_exists(home, slot, nonce) {
        return None;
    }
    let kept: KeptPathFact = read_kept_path(home, slot, nonce)?;
    let differs: bool = kept_path_still_differs(clone_root, &kept).ok()?;
    if !differs {
        return None;
    }
    return Some(format!(
        "the tree is kept at once because {} still differs from the tree the add started from",
        String::from_utf8_lossy(kept.path.as_slice())
    ));
}

/// Whether an unanswered-proof record belongs to this add,
/// even when its receipts show the proof must run again.
fn read_unanswered_proof_exists(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> bool {
    return super::add_proof_unanswered::read_unanswered_proof(home, slot, nonce).is_some();
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_kept_path_tests.rs"]
mod tests;
