//! What:
//!  The record of one recovery's second clone,
//!  and the private slot name derived from the slot being recovered.
//! Why:
//!  A recovery command killed while its second clone stands leaves this record,
//!  so the next command removes that clone and no other:
//!  every field is checked against this add's binding record before anything is unmounted or destroyed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const pending = readCompareClone(home, slot, record); // null: none
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    read_regular_file,
};
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
/// The record's suffix,
/// kept beside the other names the record folder holds.
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::COMPARE_CLONE_SUFFIX;
use std::path::{
    Path,
    PathBuf,
};

/// The most bytes one compare-clone record may take.
const COMPARE_CLONE_LIMIT: u64 = 8 * 1024;

/// The prefix of a private slot that holds a fresh clone for comparison.
const RECOVERY_SLOT_PREFIX: &str = "cli-git-recovery-";

/// The record name of one recovery's second clone.
pub(crate) fn compare_clone_name(slot: &str) -> String {
    return format!("{slot}{COMPARE_CLONE_SUFFIX}");
}

/// The private slot name derived from the real slot.
pub(crate) fn recovery_slot(slot: &str) -> String {
    let digest = sha256(slot.as_bytes());
    return format!(
        "{RECOVERY_SLOT_PREFIX}{}",
        hexadecimal_of_bytes(&digest[..8])
    );
}

/// One compare-clone record's fields.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CompareClone {
    /// The private slot under the worktrees folder.
    pub(crate) temp_slot: String,
    /// The second clone's dataset name.
    pub(crate) clone: String,
    /// The origin snapshot both clones share.
    pub(crate) snapshot: String,
    /// The held identity of the private slot folder.
    pub(crate) folder: ObjectId,
}

/// Read this add's compare-clone record,
/// refusing any field that names another slot,
/// add,
/// snapshot or dataset.
///
/// # Errors
/// The record cannot be read,
/// is damaged,
/// or names a second clone this add did not make.
pub(crate) fn read_compare_clone(
    home: &Path,
    slot: &str,
    nonce: &RequestNonce,
    clone_dataset: &str,
    origin_snapshot: &str,
) -> Result<Option<CompareClone>, String> {
    let path: PathBuf = home.join(compare_clone_name(slot));
    let bytes: Vec<u8> = match read_regular_file(path.as_path(), COMPARE_CLONE_LIMIT) {
        Ok(found) => found,
        Err(ReadRefusal::Missing) => return Ok(None),
        Err(refusal) => {
            return Err(format!(
                "the compare-clone record {} cannot be read ({refusal:?})",
                path.display()
            ));
        }
    };
    let text: String = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_not_text) => {
            return Err(format!(
                "the compare-clone record {} is not text",
                path.display()
            ));
        }
    };
    let mut record_slot: Option<String> = None;
    let mut record_nonce: Option<String> = None;
    let mut temp_slot: Option<String> = None;
    let mut clone: Option<String> = None;
    let mut snapshot: Option<String> = None;
    let mut folder: Option<String> = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!(
                "the compare-clone record {} holds a line without `=`",
                path.display()
            ));
        };
        match key {
            "slot" => record_slot = Some(String::from(value)),
            "nonce" => record_nonce = Some(String::from(value)),
            "tempSlot" => temp_slot = Some(String::from(value)),
            "clone" => clone = Some(String::from(value)),
            "snapshot" => snapshot = Some(String::from(value)),
            "folder" => folder = Some(String::from(value)),
            _other => {
                return Err(format!(
                    "the compare-clone record {} names an unknown field `{key}`",
                    path.display()
                ));
            }
        }
    }
    let (
        Some(found_slot),
        Some(found_nonce),
        Some(found_temp_slot),
        Some(found_clone),
        Some(found_snapshot),
        Some(found_folder),
    ) = (
        record_slot,
        record_nonce,
        temp_slot,
        clone,
        snapshot,
        folder,
    )
    else {
        return Err(format!(
            "the compare-clone record {} is incomplete",
            path.display()
        ));
    };
    if found_slot != slot || found_nonce != nonce.as_str() {
        return Err(format!(
            "the compare-clone record {} belongs to another slot or add",
            path.display()
        ));
    }
    let expected_slot: String = recovery_slot(slot);
    let container: &str = match clone_dataset.rsplit_once('/') {
        Some((container, _leaf)) => container,
        None => {
            return Err(String::from(
                "the clone dataset has no container for the compare-clone record",
            ));
        }
    };
    let expected_clone: String = format!("{container}/{expected_slot}");
    if found_temp_slot != expected_slot
        || found_clone != expected_clone
        || found_snapshot != origin_snapshot
    {
        return Err(format!(
            "the compare-clone record {} names a second clone this add did not make",
            path.display()
        ));
    }
    let Some(parsed_folder) = ObjectId::decode(found_folder.as_str()) else {
        return Err(format!(
            "the compare-clone record {} names a folder identity that cannot be read",
            path.display()
        ));
    };
    return Ok(Some(CompareClone {
        temp_slot: found_temp_slot,
        clone: found_clone,
        snapshot: found_snapshot,
        folder: parsed_folder,
    }));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_compare_clone_record_tests.rs"]
mod tests;
