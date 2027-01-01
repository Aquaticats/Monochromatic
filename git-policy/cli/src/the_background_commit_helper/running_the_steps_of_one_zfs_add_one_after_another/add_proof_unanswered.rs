//! What:
//!  The record that an interrupted add's tree proof ended because the root handler did not answer its mount request,
//!  and the shortcut that keeps the tree at once until the handler answers again.
//! Why:
//!  A proof whose mount request went unanswered leaves the tree kept;
//!  without a record every later forwarded command pays the mount wait again.
//!  The record only ever keeps,
//!  never destroys,
//!  and a record that cannot be read or belongs to another add is treated as absent.
//!  Once a receipt shows the handler answered a request after the record was written,
//!  the proof is tried again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! publishUnansweredProof(home, slot, record, receipts);
//! const kept = unansweredProofShortcut(home, slot, nonce, slotPath, receipts);
//! ```

use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::unanswered_proof_name;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::read_regular_file;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file;
use std::path::{
    Path,
    PathBuf,
};

/// The kind line that tells this record from the kept-path record.
const UNANSWERED_PROOF_KIND: &str = "proof-unanswered";

/// The most bytes one unanswered-proof record may take.
const UNANSWERED_PROOF_LIMIT: u64 = 8 * 1024;

/// One answer the proof got no reply for:
/// which tree was kept and which answer was seen at the time.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct UnansweredProof {
    /// The clone dataset named in the kept-tree sentence.
    clone_dataset: String,
    /// The origin snapshot named in the kept-tree sentence.
    origin_snapshot: String,
    /// The latest receipt answer seen when the record was written,
    /// in milliseconds since the epoch.
    answered_through_millis: Option<u64>,
}

/// What:
///  The receipt folder this thread reads.
/// Why:
///  A control hands in a fixture receipt folder without touching `/run` or the process environment,
///  and a release reads the live root-owned folder.
pub(crate) fn receipts_for_this_thread() -> ReceiptsFolder {
    #[cfg(test)]
    if let Some(folder) = RECEIPTS_FOLDER_FOR_THIS_THREAD.with(|cell| {
        return cell.borrow().clone();
    }) {
        return folder;
    }
    return ReceiptsFolder::live();
}

// A control's own receipt folder for this thread.
#[cfg(test)]
thread_local! {
    /// The receipt folder this thread's proof reads;
    /// nothing outside a control.
    static RECEIPTS_FOLDER_FOR_THIS_THREAD: std::cell::RefCell<Option<ReceiptsFolder>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
///  The receipt folder a control stands in for this thread,
///  cleared when the value is dropped.
#[cfg(test)]
pub(crate) struct ReceiptsForTheControl;

/// Clear the receipt folder this thread was given.
#[cfg(test)]
impl Drop for ReceiptsForTheControl {
    fn drop(&mut self) {
        RECEIPTS_FOLDER_FOR_THIS_THREAD.with(|cell| {
            let _taken: Option<ReceiptsFolder> = cell.borrow_mut().take();
        });
    }
}

/// What:
///  Read this thread's proof against receipts at `directory`,
///  owned by `owner`.
#[cfg(test)]
pub(crate) fn a_control_uses_receipts_at(
    directory: PathBuf,
    owner: u32,
) -> ReceiptsForTheControl {
    RECEIPTS_FOLDER_FOR_THIS_THREAD.with(|cell| {
        let _old: Option<ReceiptsFolder> = cell
            .borrow_mut()
            .replace(ReceiptsFolder::at(directory, owner));
    });
    return ReceiptsForTheControl;
}

/// What:
///  The sentence that names what is kept,
///  that the root handler did not answer,
///  and both ways forward.
pub(crate) fn unanswered_proof_line(
    slot: &str,
    slot_path: &Path,
    clone_dataset: &str,
    origin_snapshot: &str,
) -> String {
    return format!(
        "the root handler did not answer the mount request for the worktree at `{slot}` ({}), so the tree, clone `{clone_dataset}` and snapshot `{origin_snapshot}` are kept. Ways forward: check or start the root handler's service `reconcile-git-worktree-clone-mounts.service`, then run the add again at `{slot}`; if you no longer need this copy, request removal with `git worktree remove --force -- {slot}`",
        slot_path.display()
    );
}

/// Write the record of a proof whose mount request got no answer.
///
/// # Errors
/// The record cannot be written.
pub(crate) fn publish_unanswered_proof(
    home: &Path,
    slot: &str,
    record: &BindingRecord,
    receipts: &ReceiptsFolder,
) -> Result<(), String> {
    let through: String = match receipts.latest_receipt_millis() {
        Some(millis) => millis.to_string(),
        None => String::from("-"),
    };
    let text: String = format!(
        "kind={UNANSWERED_PROOF_KIND}\nnonce={}\nclone={}\nsnapshot={}\nthrough={through}\n",
        record.nonce.as_str(),
        record.clone_dataset,
        record.origin_snapshot
    );
    let path: PathBuf = home.join(unanswered_proof_name(slot));
    if let Err(error) = replace_private_file(path.as_path(), text.as_bytes()) {
        return Err(format!(
            "the unanswered-proof record {} cannot be written ({error})",
            path.display()
        ));
    }
    return Ok(());
}

/// Read this add's unanswered-proof record,
/// or nothing when it is missing,
/// belongs to another add,
/// or is damaged.
pub(crate) fn read_unanswered_proof(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
) -> Option<UnansweredProof> {
    let path: PathBuf = home.join(unanswered_proof_name(slot));
    let bytes: Vec<u8> = read_regular_file(path.as_path(), UNANSWERED_PROOF_LIMIT).ok()?;
    let text: String = String::from_utf8(bytes).ok()?;
    let mut kind: Option<String> = None;
    let mut record_nonce: Option<String> = None;
    let mut clone_dataset: Option<String> = None;
    let mut origin_snapshot: Option<String> = None;
    let mut through: Option<Option<u64>> = None;
    for line in text.lines() {
        let (key, value) = line.split_once('=')?;
        match key {
            "kind" => kind = Some(String::from(value)),
            "nonce" => record_nonce = Some(String::from(value)),
            "clone" => clone_dataset = Some(String::from(value)),
            "snapshot" => origin_snapshot = Some(String::from(value)),
            "through" => {
                if value == "-" {
                    through = Some(None);
                } else {
                    let millis: u64 = value.parse().ok()?;
                    through = Some(Some(millis));
                }
            }
            _other => return None,
        }
    }
    if kind.as_deref() != Some(UNANSWERED_PROOF_KIND) {
        return None;
    }
    if record_nonce.as_deref() != Some(nonce.as_str()) {
        return None;
    }
    let clone_dataset_value: String = clone_dataset?;
    let origin_snapshot_value: String = origin_snapshot?;
    if clone_dataset_value.is_empty() || origin_snapshot_value.is_empty() {
        return None;
    }
    return Some(UnansweredProof {
        clone_dataset: clone_dataset_value,
        origin_snapshot: origin_snapshot_value,
        answered_through_millis: through?,
    });
}

/// Remove one slot's unanswered-proof record.
pub(crate) fn remove_unanswered_proof(
    home: &Path,
    slot: &str,
) {
    let path: PathBuf = home.join(unanswered_proof_name(slot));
    let _removed: std::io::Result<()> = std::fs::remove_file(path.as_path());
}

/// Whether a receipt shows the handler answered after `answered_through_millis`.
fn handler_answered_since(
    receipts: &ReceiptsFolder,
    answered_through_millis: Option<u64>,
) -> bool {
    let Some(current) = receipts.latest_receipt_millis() else {
        return false;
    };
    return match answered_through_millis {
        None => true,
        Some(seen) => current > seen,
    };
}

/// What:
///  Keep the tree at once from this add's unanswered-proof record.
/// Why:
///  The record answers until a receipt shows the handler answered after it was written;
///  then the proof is tried again instead.
pub(crate) fn unanswered_proof_shortcut(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    slot_path: &Path,
    receipts: &ReceiptsFolder,
) -> Option<String> {
    let proof: UnansweredProof = read_unanswered_proof(home, slot, nonce)?;
    if handler_answered_since(receipts, proof.answered_through_millis) {
        return None;
    }
    return Some(unanswered_proof_line(
        slot,
        slot_path,
        proof.clone_dataset.as_str(),
        proof.origin_snapshot.as_str(),
    ));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_unanswered_tests.rs"]
mod tests;
