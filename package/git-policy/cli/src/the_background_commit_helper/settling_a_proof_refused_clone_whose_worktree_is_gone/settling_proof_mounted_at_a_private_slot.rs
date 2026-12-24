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
/// Import the one read of a test-only switch.
/// What:
///     `test_only_switches` is a module of this program.
///     Its `text` answers an environment variable in a build made for tests
///     and nothing in a release.
/// Why:
///     The stop points of this file must not exist in a release.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as testOnlySwitches from './test-only-switches';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_fill_tree_store::FillTreeProof;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::wait_for_the_mount;
/// Import the reader of one dataset's mount at one folder.
/// What:
///     `the_mount_at` answers the identity of the mount when that dataset is mounted there,
/// else `None`.
/// Why:
///     A mount a dead pass left has to be seen before the slot is prepared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theMountAt } from './add-mount';
/// ```
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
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
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_untouched_clone::a_gone_clone_needs_no_proof;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_unmount::{
    AddedCloneUnmount,
    cancel_a_pending_mount,
    unmount_a_recorded_clone,
};
/// Import the folder's identity,
/// the pointer's text,
/// the wait for the handler and the remover.
/// What:
///     `ObjectId` is a folder's identity on disk,
///     `the_recovery_pointer` is the text written into the folder's `.git`,
///     the wait ends when the root handler has dropped its record of the slot,
///     and `remove_the_recovery_slot` removes that folder and no other.
/// Why:
///     The private slot is put away as the recovery slot of a comparison clone is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForTheHandlerSlotRecordToEnd, removeTheRecoverySlot } from './recovery-slot-cleanup';
/// ```
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_proof_recovery_slot_cleanup::{
    remove_the_recovery_slot,
    the_recovery_pointer,
    wait_for_the_handler_slot_record_to_end,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId;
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

/// What:
///     `pub const` is a named text the whole program and its tests can read.
///     `&str` is a borrowed view of text,
///     not the owned,
///     growable `String`.
/// Why:
///     A test names the point where the service is to die,
///     and a text fixed at build time needs no allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SETTLE_STOP_VARIABLE = 'CLI_GIT_TEST_ONLY_SETTLE_STOP_AT';
/// ```
pub const SETTLE_STOP_VARIABLE: &str = "CLI_GIT_TEST_ONLY_SETTLE_STOP_AT";

/// What:
///     `libc::raise(libc::SIGKILL)` makes this process send itself the signal that ends it at once,
///     with no cleanup code run.
///     `unsafe` marks a call into C that the compiler cannot check.
///     `.as_deref()` views the owned `Option<String>` as `Option<&str>`,
///     so it compares with `Some(point)`.
/// Why:
///     A test needs the service to die between two steps of a proof,
///     exactly as a kill from outside would.
///     A build without the `test-only-switches` feature never reads the variable,
///     so this does nothing there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (testOnlyText(SETTLE_STOP_VARIABLE) === point) process.kill(process.pid, 'SIGKILL');
/// ```
fn end_the_process_here_when_a_test_asks(point: &str) {
    if test_only_switches::text(SETTLE_STOP_VARIABLE).as_deref() == Some(point) {
        // SAFETY: the call sends this process a signal and touches nothing else.
        unsafe { libc::raise(libc::SIGKILL) };
    }
}

/// What:
///     The reason a person reads when the recorded slot path cannot be read as text.
/// Why:
///     The private slot is made beside the recorded one,
///     which needs the path as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_SLOT_PATH_IS_NOT_TEXT = 'the recorded slot path is not UTF-8 text, ...';
/// ```
const THE_SLOT_PATH_IS_NOT_TEXT: &str =
    "the recorded slot path is not UTF-8 text, so the clone cannot be mounted to be proved";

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

/// What:
///     Remove the private slot folder the way the fresh comparison clone's recovery does:
///     after the root handler has ended its record of the slot,
///     only the folder that was prepared,
///     and only while it holds nothing but the pointer written for it.
///     `&dyn Fn(&str) -> bool` is a borrowed function,
///     here the wait for the handler.
/// Why:
///     A folder removed while the handler still holds its identity is refused when it is made again,
///     and a person's entry in it is not this program's to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putThePrivateSlotFolderAway(privatePath, identity, record, recordEnded): void
/// ```
///
/// # Errors
/// The handler still holds its record of the slot,
/// the record names no checkout,
/// or the folder cannot be examined or removed.
pub(super) fn put_the_private_slot_folder_away(
    private_path: &Path,
    identity: &ObjectId,
    record: &BindingRecord,
    record_ended: &dyn Fn(&str) -> bool,
) -> Result<(), String> {
    // `.parent()` and `.file_name()` answer `Option`s; a pair of them is taken apart at once.
    let (Some(worktrees_parent), Some(private_slot)) = (
        private_path.parent(),
        private_path.file_name().and_then(|name| return name.to_str()),
    ) else {
        return Err(String::from("the private proof slot names no folder"));
    };
    // The checkout is the folder holding the repository's `.git`.
    let Some(checkout) = record
        .repository_path()
        .and_then(|common| return common.parent().map(Path::to_path_buf))
    else {
        return Err(String::from("the record names no checkout folder"));
    };
    // `!` is "not": the folder stays while the handler holds its record.
    if !record_ended(private_slot) {
        return Err(format!(
            "the root handler still holds its record of the private proof slot {}, so the folder stays for the next pass",
            private_path.display()
        ));
    }
    // `.as_str()` lends the pointer's text to the remover, which compares the file with it.
    let pointer: String = the_recovery_pointer(checkout.as_path(), private_slot);
    return remove_the_recovery_slot(
        worktrees_parent,
        private_slot,
        identity,
        pointer.as_str(),
    );
}

/// Unmount the clone from its private slot,
/// put its slot property back and remove the private slot folder.
fn put_the_clone_and_private_slot_away(
    common_dir: &Path,
    record: &BindingRecord,
    original_slot: &str,
    private_path: &Path,
    identity: &ObjectId,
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
        // A test ends the process here: unmounted, the slot property still naming the private slot.
        end_the_process_here_when_a_test_asks("unmounted");
        if let Err(error) =
            device.set_clone_slot(record.clone_dataset.as_str(), original_slot)
        {
            problems.push(format!(
                "the clone's slot property could not be put back to `{original_slot}` ({error})"
            ));
        }
        if let Err(said) = put_the_private_slot_folder_away(
            private_path,
            identity,
            record,
            &wait_for_the_handler_slot_record_to_end,
        ) {
            problems.push(said);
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
///     Unmount the clone from its private slot when an earlier pass left it mounted there.
///     `Result<(), String>` is "nothing,
///     or the text of a refusal";
///     `()` is the empty value,
///     like `void`.
/// Why:
///     A service that dies between the mount and the unmount leaves the mount standing.
///     Unmounting loses nothing:
///     the clone keeps every file,
///     and the proof that follows mounts it again and compares the whole tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unmountWhatADeadPassLeft(commonDir, record, slotPath, privateSlot, device): void
/// ```
///
/// # Errors
/// The mounts cannot be read,
/// or the clone cannot be unmounted,
/// which keeps the clone.
fn unmount_what_a_dead_pass_left(
    common_dir: &Path,
    record: &BindingRecord,
    slot_path: &Path,
    private_slot: &str,
    device: &OpenedDevice,
) -> Result<(), String> {
    // `.parent()` answers the folder holding the slot, as `Some`, or `None` for a root path.
    // `let Some(x) = y else { ... }` takes the value out, or leaves through the block.
    let Some(worktrees_parent) = slot_path.parent() else {
        return Err(String::from("the slot path has no parent folder"));
    };
    // `.join(...)` appends one name to a path and answers a new owned path.
    let private_path: PathBuf = worktrees_parent.join(private_slot);
    // What:     `the_mount_at` answers `Some` when this clone is mounted at that folder.
    //           `.is_none()` is true for "no such mount".
    // Why:      With no mount there is nothing to do, the usual case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (theMountAt(privatePath, record.cloneDataset) === undefined) return;
    // ```
    if the_mount_at(private_path.as_path(), record.clone_dataset.as_str())?.is_none() {
        // `Ok(())` is the success variant holding nothing.
        return Ok(());
    }
    // A `git worktree add` run since the death may have named the slot back; the handler reads this name.
    device.set_clone_slot(record.clone_dataset.as_str(), private_slot)?;
    // `match` takes each variant of the answer apart; `_lines` is log text nobody here prints.
    return match unmount_a_recorded_clone(common_dir, private_path.as_path(), record, device) {
        Ok((AddedCloneUnmount::Unmounted, _lines)) => Ok(()),
        Ok((AddedCloneUnmount::HeldByAnotherNamespace, _lines)) => Err(format!(
            "another mount namespace holds the clone `{}` at `{}`, where an earlier pass left it mounted. Ways forward: end the process that holds it, then run the command again",
            record.clone_dataset,
            private_path.display()
        )),
        Err(refusal) => Err(refusal.message),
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
        None => return Err(String::from(THE_SLOT_PATH_IS_NOT_TEXT)),
    };
    let private_slot: String = private_slot_name(request.slot);
    // What:     `?` hands a refusal to the caller at once; the call answers nothing on success.
    // Why:      A pass that died while the clone was mounted at the private slot left it there,
    //           and the next line refuses a slot folder that shows the clone's files.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unmountWhatADeadPassLeft(commonDir, record, slotPath, privateSlot, device);
    // ```
    unmount_what_a_dead_pass_left(
        request.common_dir,
        record,
        slot_path.as_path(),
        private_slot.as_str(),
        device,
    )?;
    // A clone nobody wrote into since it was made is proved without a mount.
    if a_gone_clone_needs_no_proof(device, request.home, record, private_slot.as_str())? {
        return Ok(());
    }
    let fills = fill_proof_for_settle(request.home, request.slot, record)?;
    proof_names_the_adds_origin(&fills.proof, record)?;
    let (private_path, identity) =
        prepare_the_recovery_slot(record, slot_path.as_path(), private_slot.as_str())?;
    if let Err(reason) = mount_the_clone_at_the_private_slot(
        device,
        record,
        private_slot.as_str(),
        private_path.as_path(),
    ) {
        // What:     The request is cancelled first; `match` puts the slot away only once that is done.
        // Why:      A request left standing is served whenever the root handler runs next,
        //           by then with the slot property naming a slot somebody uses again.
        //           A cancel that fails leaves the property naming the private slot, which nobody uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // cancelAPendingMount(device, clone); putTheCloneAndPrivateSlotAway(...);
        // ```
        let cleanup: Result<(), String> =
            match cancel_a_pending_mount(device, record.clone_dataset.as_str()) {
                Ok(()) => put_the_clone_and_private_slot_away(
                    request.common_dir,
                    record,
                    request.slot,
                    private_path.as_path(),
                    &identity,
                    device,
                ),
                Err(said) => Err(said),
            };
        return Err(the_refusal_and_its_cleanup(reason, cleanup));
    }
    // A test ends the process here: mounted at the private slot, nothing proved yet.
    end_the_process_here_when_a_test_asks("mounted");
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
                        &identity,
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
                        &identity,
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
                        &identity,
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
        &identity,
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
