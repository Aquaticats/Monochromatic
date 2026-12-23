//! What:
//!  Proving a gone-worktree clone's tree at a private slot the root handler can mount.
//! Why:
//!  A clone whose worktree folder and Git registration are gone cannot be mounted at its original slot:
//!  the root handler walks that slot for its folder,
//!  its `.git` pointer and its recorded identity,
//!  and refuses when the folder is gone or was replaced by a new one.
//!  A private slot under `.claude/worktrees` with the recovery pointer the fresh comparison clone uses
//!  passes the handler's first observation,
//!  lets the clone's intent log replay,
//!  and gives the add's own tree proof a mounted root to compare.
//!  The clone's slot property is put back and the private slot folder is removed before the answer,
//!  so a refused proof leaves the clone and its properties as it found them.

use super::settling_clone_pool::TheSettleProofRequest;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::FillTreeProof;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::wait_for_the_mount;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_fresh_clone::{
    fill_proof_for_settle,
    proof_names_the_adds_origin,
    the_clone_holds_only_the_adds_changes,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_fresh_clone_cleanup::prepare_the_recovery_slot;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_objects::check_the_tree_against_digest;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_tree::the_tree_is_kept_line;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_untouched_clone::an_unmounted_clone_is_as_it_was_made;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_unmount::{
    AddedCloneUnmount,
    unmount_a_recorded_clone,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_writes_after_the_comparison::WritesAfterTheComparison;
use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// The prefix of the private slot that holds the clone for its proof.
const PRIVATE_SETTLE_SLOT_PREFIX: &str = "cli-git-settle-";

/// Wait for a mount without writing a notice.
fn no_mount_notice(_elapsed: Duration) {}

/// The private slot name derived from the clone's own slot name.
fn private_slot_name(slot: &str) -> String {
    let digest: [u8; 32] = sha256(slot.as_bytes());
    return format!(
        "{PRIVATE_SETTLE_SLOT_PREFIX}{}",
        hexadecimal_of_bytes(&digest[..8])
    );
}

/// Mount the clone at its private proof slot and wait for the root handler.
fn mount_the_clone_at_the_private_slot(
    device: &OpenedDevice,
    record: &BindingRecord,
    private_slot: &str,
    private_path: &Path,
) -> Result<(), String> {
    device.set_clone_slot(record.clone_dataset.as_str(), private_slot)?;
    let nonce: RequestNonce = match RequestNonce::fresh() {
        Ok(nonce) => nonce,
        Err(refusal) => return Err(refusal.message()),
    };
    device.request_the_mount(record.clone_dataset.as_str(), &nonce)?;
    if wait_for_the_mount(
        private_path,
        record.clone_dataset.as_str(),
        no_mount_notice,
    )
    .is_err()
    {
        return Err(format!(
            "the root handler did not mount the clone `{}` at its private proof slot `{}`. Ways forward: check or start the root handler's service `reconcile-git-worktree-clone-mounts.service`, then run the command again",
            record.clone_dataset,
            private_path.display()
        ));
    }
    return Ok(());
}

/// Unmount the clone from its private slot,
/// put its slot property back and remove the private slot folder.
fn put_the_clone_and_private_slot_away(
    common_dir: &Path,
    record: &BindingRecord,
    original_slot: &str,
    private_path: &Path,
    device: &OpenedDevice,
) -> Result<(), String> {
    let mut problems: Vec<String> = Vec::new();
    match unmount_a_recorded_clone(common_dir, private_path, record, device) {
        Ok((AddedCloneUnmount::Unmounted, _lines)) => {}
        Ok((AddedCloneUnmount::HeldByAnotherNamespace, _lines)) => {
            problems.push(format!(
                "another mount namespace holds the clone `{}` at `{}`",
                record.clone_dataset,
                private_path.display()
            ));
        }
        Err(refusal) => problems.push(refusal.message),
    }
    if problems.is_empty() {
        if let Err(error) =
            device.set_clone_slot(record.clone_dataset.as_str(), original_slot)
        {
            problems.push(format!(
                "the clone's slot property could not be put back to `{original_slot}` ({error})"
            ));
        }
        let pointer: PathBuf = private_path.join(".git");
        match std::fs::remove_file(pointer.as_path()) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => problems.push(format!(
                "the private proof slot's pointer {} could not be removed ({error})",
                pointer.display()
            )),
        }
        match std::fs::remove_dir(private_path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => problems.push(format!(
                "the private proof slot {} could not be removed ({error})",
                private_path.display()
            )),
        }
    }
    if problems.is_empty() {
        return Ok(());
    }
    return Err(problems.join("; "));
}

/// Combine a proof refusal with what putting the private slot away answered.
fn the_refusal_and_its_cleanup(
    refusal: String,
    cleanup: Result<(), String>,
) -> String {
    return match cleanup {
        Ok(()) => refusal,
        Err(said) => format!("{refusal}; {said}"),
    };
}

/// What:
///  Prove the gone-worktree clone's tree through a private slot the root handler mounts.
/// Why:
///  The add's own proof compares a mounted clone tree,
///  and the original slot cannot be mounted once its folder and registration are gone.
///  The private slot holds the clone only for the comparison,
///  its write watch stays armed through the unmount,
///  and the clone is put back before any answer.
///
/// # Errors
/// The fill proof or its origin is refused,
/// the root handler does not mount the clone,
/// the tree differs from the add's proof,
/// a late write arrived after the comparison,
/// or the private slot cannot be put away.
pub(crate) fn prove_the_gone_clones_tree(
    request: TheSettleProofRequest<'_>,
    device: &OpenedDevice,
) -> Result<(), String> {
    let record: &BindingRecord = request.record;
    let slot_path: PathBuf = match record.slot_path() {
        Some(path) => path,
        None => return Err(String::from("the record names no slot path")),
    };
    let private_slot: String = private_slot_name(request.slot);
    let private_at: PathBuf = slot_path.with_file_name(private_slot.as_str());
    // A clone nobody wrote into since it was made is proved without a mount.
    if an_unmounted_clone_is_as_it_was_made(
        device,
        request.home,
        request.slot,
        record,
        [slot_path.as_path(), private_at.as_path()],
    )? {
        return Ok(());
    }
    let fills = fill_proof_for_settle(request.home, request.slot, record)?;
    proof_names_the_adds_origin(&fills.proof, record)?;
    let (private_path, _identity) =
        prepare_the_recovery_slot(record, slot_path.as_path(), private_slot.as_str())?;
    if let Err(reason) = mount_the_clone_at_the_private_slot(
        device,
        record,
        private_slot.as_str(),
        private_path.as_path(),
    ) {
        let cleanup = put_the_clone_and_private_slot_away(
            request.common_dir,
            record,
            request.slot,
            private_path.as_path(),
            device,
        );
        return Err(the_refusal_and_its_cleanup(reason, cleanup));
    }
    let writes: WritesAfterTheComparison = match &fills.proof {
        FillTreeProof::OriginSnapshot(_) => {
            match the_clone_holds_only_the_adds_changes(
                request.common_dir,
                request.home,
                request.slot,
                record,
                private_path.as_path(),
                device,
                fills.compare_always,
            ) {
                Ok(writes) => writes,
                Err(reason) => {
                    let kept: String = the_tree_is_kept_line(
                        request.slot,
                        slot_path.as_path(),
                        record.clone_dataset.as_str(),
                        record.origin_snapshot.as_str(),
                        reason.as_str(),
                    );
                    let cleanup = put_the_clone_and_private_slot_away(
                        request.common_dir,
                        record,
                        request.slot,
                        private_path.as_path(),
                        device,
                    );
                    return Err(the_refusal_and_its_cleanup(kept, cleanup));
                }
            }
        }
        FillTreeProof::Legacy(mount) => {
            let armed: WritesAfterTheComparison = match WritesAfterTheComparison::watch_every_folder(private_path.as_path()) {
                Ok(armed) => armed,
                Err(reason) => {
                    let cleanup = put_the_clone_and_private_slot_away(
                        request.common_dir,
                        record,
                        request.slot,
                        private_path.as_path(),
                        device,
                    );
                    return Err(the_refusal_and_its_cleanup(
                        format!("the clone tree's write watch could not be armed ({reason})"),
                        cleanup,
                    ));
                }
            };
            let mut checked: Result<(), String> =
                check_the_tree_against_digest(private_path.as_path(), Some(mount.as_str()));
            if checked.is_ok() && request.baseline != Some(mount.as_str()) {
                checked = check_the_tree_against_digest(private_path.as_path(), request.baseline);
            }
            match checked {
                Ok(()) => armed,
                Err(reason) => {
                    let kept: String = the_tree_is_kept_line(
                        request.slot,
                        slot_path.as_path(),
                        record.clone_dataset.as_str(),
                        record.origin_snapshot.as_str(),
                        reason.as_str(),
                    );
                    let cleanup = put_the_clone_and_private_slot_away(
                        request.common_dir,
                        record,
                        request.slot,
                        private_path.as_path(),
                        device,
                    );
                    return Err(the_refusal_and_its_cleanup(kept, cleanup));
                }
            }
        }
    };
    let cleanup = put_the_clone_and_private_slot_away(
        request.common_dir,
        record,
        request.slot,
        private_path.as_path(),
        device,
    );
    if let Err(said) = cleanup {
        return Err(format!(
            "the clone was proved, but its private proof slot could not be put away ({said})"
        ));
    }
    let why: String = match writes.what_changed_since_it_was_armed() {
        Ok(None) => return Ok(()),
        Ok(Some(found)) => found.why,
        Err(reason) => format!("the write watch could not be read after the unmount ({reason})"),
    };
    return Err(the_tree_is_kept_line(
        request.slot,
        slot_path.as_path(),
        record.clone_dataset.as_str(),
        record.origin_snapshot.as_str(),
        why.as_str(),
    ));
}
