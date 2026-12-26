//! What:
//!  A second clone made for a comparison that found nothing and could not be removed afterwards:
//!  the add hands it to the commit service and goes on,
//!  and the service removes it later with the snapshot it was made from.
//! Why:
//!  The comparison has answered,
//!  so the add owes its person a worktree,
//!  while the snapshot cannot be destroyed as long as a clone of it stands.
//!  What the removal needs,
//!  the binding and the second clone's record,
//!  is kept in a folder of its own,
//!  so the add's ordinary cleanup of a second clone reads it later unchanged.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (handOverASecondCloneThatWillNotGo(device, record, unanswered)) finishWithGitsOwnCheckout();
//! const lines = settleLeftOverComparisonClones(commonDir);
//! ```

/// Import the removal of a second clone.
/// What:
///  `clean_up_compare_clone` unmounts and destroys the second clone one record names,
///  with its slot folder and its record.
/// Why:
///  The hand-over tries it once more,
///  and the service runs it later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanUpCompareClone } from './add_proof_compare_clone_cleanup';
/// ```
use super::add_proof_compare_clone_cleanup::clean_up_compare_clone;
/// Import the name of the second clone's record.
/// What:
///  `compare_clone_name` answers the file name for one slot.
/// Why:
///  A record that stands says a second clone was not removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareCloneName } from './add_proof_compare_clone_record';
/// ```
use super::add_proof_compare_clone_record::compare_clone_name;
/// Import the reader of the second clone's record.
/// What:
///  `read_compare_clone` answers what the record says about the second clone,
/// its dataset's name among it.
/// Why:
///  The pool is asked for that dataset's GUID,
/// the number the handler's requests are filed under.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readCompareClone } from './add_proof_compare_clone_record';
/// ```
use super::add_proof_compare_clone_record::read_compare_clone;
/// Import the number that names one dataset.
/// What:
///  `DatasetGuid` wraps the 64-bit number the pool gives a dataset for its whole life.
/// Why:
///  A later clone may take the same name and never the same GUID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DatasetGuid } from './dataset_guid';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// Import the folder of requests the handler has not answered.
/// What:
///  `UnansweredRequests` reads the entries a wait files before it asks the root handler for something.
/// Why:
///  An entry that still stands says the handler has not answered it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { UnansweredRequests } from './unanswered_requests_folder';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::unanswered_requests_folder::UnansweredRequests;
/// The folder that holds what is left,
/// named beside the other names the record folder holds.
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::LEFT_OVER_FOLDER;
/// Import the line said at once.
/// What:
///  `say` writes one line to standard error.
/// Why:
///  The person reads what is left while the add goes on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { say } from './add_proof_clone_written_record';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_proof_clone_written_record::say;
/// Import the opened pool device.
/// What:
///  `OpenedDevice` is the open handle of `/dev/zfs`.
/// Why:
///  The removal asks it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { OpenedDevice } from './add_zfs';
/// ```
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
/// Import the add's binding record.
/// What:
///  `BindingRecord` is what the add wrote down about its clone.
/// Why:
///  It names the snapshot and the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BindingRecord } from './binding_record';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
/// Import the reader of a binding record.
/// What:
///  `read_binding` reads one slot's binding out of a folder.
/// Why:
///  The service reads the copy kept for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readBinding } from './record_publication';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
/// Import the record folder's names.
/// What:
///  `home_folder` is the folder the records stand in,
///  `binding_name` the binding's file name.
/// Why:
///  The hand-over copies the binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bindingName, homeFolder } from './registration_home';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
/// Import the borrowed and the owned path.
/// What:
///  `Path` is a borrowed view and `PathBuf` owns its bytes.
/// Why:
///  Folders are built and read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string paths.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Move what one add's second clone needs for its removal into a folder of its own.
///  The record of the second clone goes last,
///  so a kill before that leaves it where every later step still finds it.
/// Why:
///  The add's records are removed when it ends.
///
/// # Errors
/// The record names no slot,
/// or a file cannot be written.
fn keep_for_the_service(
    home: &Path,
    slot: &str,
    nonce: &str,
) -> Result<(), String> {
    let kept: PathBuf = home.join(LEFT_OVER_FOLDER).join(nonce);
    if let Err(error) = move_into(home, slot, kept.as_path()) {
        return Err(format!(
            "what is left of the comparison cannot be kept in {} ({error})",
            kept.display()
        ));
    }
    return Ok(());
}

/// Make the folder,
/// copy the binding into it and move the second clone's record there.
fn move_into(
    home: &Path,
    slot: &str,
    kept: &Path,
) -> std::io::Result<()> {
    std::fs::create_dir_all(kept)?;
    let _bytes: u64 = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::copy_file_bytes_by_reading_and_writing(
        home.join(binding_name(slot)).as_path(),
        kept.join(binding_name(slot)).as_path(),
    )?;
    return std::fs::rename(
        home.join(compare_clone_name(slot)),
        kept.join(compare_clone_name(slot)),
    );
}

/// What:
///  What an add does with a second clone that stayed only because the root handler has not answered.
///  An `enum` is a closed set of named choices,
///  like a union of two string literals.
/// Why:
///  Handing the clone over ends in Git's own checkout,
///  which is the right answer for one caller and the wrong one for the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AnUnansweredHandler = 'ends-the-add' | 'leaves-the-clone-to-the-service';
/// ```
#[derive(Clone, Copy)]
pub(crate) enum AnUnansweredHandler {
    /// End the add with everything kept:
    /// only the clone's removal stands between it and a ZFS worktree.
    EndsTheAdd,
    /// The add already finishes with Git's own checkout for another reason,
    /// so the service gets the clone.
    LeavesTheCloneToTheService,
}

/// What:
///  The two questions this file asks the pool about a second clone.
///  A `trait` is an interface.
/// Why:
///  A control answers them without a pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheSecondCloneOnThePool { remove(...): void; guid(home: string, slot: string): Guid | undefined }
/// ```
pub(crate) trait TheSecondCloneOnThePool {
    /// Unmount and destroy the second clone,
    /// or say why it stays.
    fn remove(
        &self,
        common_dir: &Path,
        home: &Path,
        slot: &str,
        worktrees_parent: &Path,
    ) -> Result<(), String>;

    /// The GUID of the second clone,
    /// or nothing when the record or the pool cannot say.
    fn guid(
        &self,
        home: &Path,
        slot: &str,
    ) -> Option<DatasetGuid>;
}

/// What:
///  The real pool's answers,
///  for the clone one add's record names.
///  `'a` says the two borrowed values live at least as long as this one.
/// Why:
///  The release hands this to the hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TheLiveSecondClone implements TheSecondCloneOnThePool { constructor(device, record) {} }
/// ```
struct TheLiveSecondClone<'a> {
    device: &'a OpenedDevice,
    record: &'a BindingRecord,
}

impl TheSecondCloneOnThePool for TheLiveSecondClone<'_> {
    fn remove(
        &self,
        common_dir: &Path,
        home: &Path,
        slot: &str,
        worktrees_parent: &Path,
    ) -> Result<(), String> {
        return clean_up_compare_clone(
            common_dir,
            home,
            slot,
            self.record,
            worktrees_parent,
            self.device,
        );
    }

    fn guid(
        &self,
        home: &Path,
        slot: &str,
    ) -> Option<DatasetGuid> {
        // What:     `.ok()??` drops the error of a `Result` and leaves at once with "nothing" when there is no value,
        //           first for the failed read and then for the missing record.
        // Why:      without a name there is no GUID to look requests up by.
        let pending = read_compare_clone(
            home,
            slot,
            &self.record.nonce,
            self.record.clone_dataset.as_str(),
            self.record.origin_snapshot.as_str(),
        )
        .ok()??;
        let identity = self.device.identity_of(pending.clone.as_str()).ok()?;
        return Some(identity.guid);
    }
}

/// What:
///  Try once more to remove a second clone this add's comparison left,
///  and hand it to the service when it still will not go.
///  Answers whether it was handed over,
///  in which case the add's origin snapshot stays for now.
/// Why:
///  A comparison that found nothing does not end the add.
///
/// # Errors
/// What is left cannot be kept for the service,
/// or the root handler has not answered and the caller said that ends the add.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverASecondCloneThatWillNotGo(device, record, unanswered): boolean
/// ```
pub(crate) fn hand_over_a_second_clone_that_will_not_go(
    device: &OpenedDevice,
    record: &BindingRecord,
    unanswered: AnUnansweredHandler,
) -> Result<bool, String> {
    return hand_over_with(
        record,
        unanswered,
        &TheLiveSecondClone {
            device,
            record,
        },
    );
}

/// What:
///  The hand-over with the pool's answers given by the caller.
///  `<P: ...>` is a type parameter:
///  any type that implements the interface.
/// Why:
///  A control runs the whole decision without a pool.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverWith<P extends TheSecondCloneOnThePool>(record, unanswered, pool: P): boolean
/// ```
fn hand_over_with<P: TheSecondCloneOnThePool>(
    record: &BindingRecord,
    unanswered: AnUnansweredHandler,
    pool: &P,
) -> Result<bool, String> {
    let (Some(common_dir), Some(slot_path), Some(slot)) = (
        record.repository_path(),
        record.slot_path(),
        record.slot_name(),
    ) else {
        return Ok(false);
    };
    let home: PathBuf = home_folder(common_dir.as_path());
    if std::fs::symlink_metadata(home.join(compare_clone_name(slot.as_str()))).is_err() {
        return Ok(false);
    }
    let Some(worktrees_parent) = slot_path.parent() else {
        return Ok(false);
    };
    // The GUID is read before the removal, which may destroy the clone and then fail at a later step.
    let guid: Option<DatasetGuid> = pool.guid(home.as_path(), slot.as_str());
    let Err(reason) = pool.remove(
        common_dir.as_path(),
        home.as_path(),
        slot.as_str(),
        worktrees_parent,
    ) else {
        return Ok(false);
    };
    // What:     `matches!(value, Pattern)` is true when the value is that choice.
    //           The `?` passes the refusal on to the caller.
    // Why:      an add that would leave the ZFS route only because the handler is late ends here.
    if matches!(unanswered, AnUnansweredHandler::EndsTheAdd) {
        refuse_while_the_handler_has_not_answered(
            common_dir.as_path(),
            slot.as_str(),
            reason.as_str(),
            guid,
        )?;
    }
    keep_for_the_service(home.as_path(), slot.as_str(), record.nonce.as_str())?;
    say(format!(
        "the second copy made to compare `{slot}` could not be removed ({reason}), so the commit service removes it later and this worktree is finished by Git's own checkout"
    )
    .as_str());
    return Ok(true);
}

/// What:
///  Refuse while a request about the second clone is still filed.
///  `Result<(), String>` is "nothing" on success and a sentence on refusal,
///  where TS would `throw`.
///  `Option<DatasetGuid>` is a GUID or nothing.
/// Why:
///  A filed request means the root handler has not answered:
///  it is late,
///  or it is not running,
///  and neither says the clone will not go.
///  Git's own checkout is for a clone that will not go,
///  so the add ends with everything kept,
///  and its next run goes on as a ZFS clone.
///  On 2026-12-25 a computer whose programs waited for the disk 80% of the time made helpers answer late (issue 7309).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseWhileTheHandlerHasNotAnswered(commonDir, slot, reason, guid?: Guid): void
/// ```
fn refuse_while_the_handler_has_not_answered(
    common_dir: &Path,
    slot: &str,
    reason: &str,
    guid: Option<DatasetGuid>,
) -> Result<(), String> {
    // no GUID, so no request can be looked up, and the clone is handed over as before
    let Some(second_clone) = guid else {
        return Ok(());
    };
    // What:     `for (_name, entry) in ..` walks the list; each element is a pair of its file's name and its text,
    //           and `_name` says the first half is not read.
    // Why:      one entry about this clone is enough.
    let mut filed: bool = false;
    for (_name, entry) in UnansweredRequests::in_the_common_dir(common_dir).the_entries() {
        if entry.guid == second_clone {
            filed = true;
        }
    }
    if !filed {
        return Ok(());
    }
    return Err(format!(
        "the root handler has not answered the request to unmount the second copy made to compare `{slot}` ({reason}). The copy may still be removed a moment later, so the worktree was not finished by Git's own checkout: the second copy, the snapshot and the add's records are kept. Check that the root handler's service `reconcile-git-worktree-clone-mounts.service` runs, then run the add again at `{slot}`, which goes on as a ZFS clone."
    ));
}

/// Remove what one kept folder names:
/// the second clone,
/// then the snapshot it was made from,
/// then the folder.
fn settle_one(
    device: &OpenedDevice,
    common_dir: &Path,
    kept: &Path,
) -> Result<(), String> {
    let listed: std::fs::ReadDir = match std::fs::read_dir(kept) {
        Ok(listed) => listed,
        Err(error) => return Err(format!("{} cannot be listed ({error})", kept.display())),
    };
    let mut named_slot: Option<String> = None;
    for entry in listed.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if let Some(named) = name.strip_suffix(".binding") {
            named_slot = Some(String::from(named));
        }
    }
    let Some(slot) = named_slot else {
        return Err(format!("{} holds no binding", kept.display()));
    };
    let record: BindingRecord = match read_binding(kept, slot.as_str()) {
        Ok(record) => record,
        Err(refusal) => {
            return Err(refusal.message(kept.join(binding_name(slot.as_str())).as_path()));
        }
    };
    let slot_path: Option<PathBuf> = record.slot_path();
    let Some(worktrees_parent) = slot_path.as_deref().and_then(Path::parent) else {
        return Err(format!("the binding of `{slot}` names no slot path"));
    };
    clean_up_compare_clone(
        common_dir,
        kept,
        slot.as_str(),
        &record,
        worktrees_parent,
        device,
    )?;
    if let (Some(guid), Some(createtxg)) = (
        record.origin_snapshot_guid,
        record.origin_snapshot_createtxg,
    ) {
        device.destroy_the_added_snapshot(
            record.pool.as_str(),
            record.origin_snapshot.as_str(),
            guid,
            createtxg,
        )?;
    }
    if let Err(error) = std::fs::remove_dir_all(kept) {
        return Err(format!("{} cannot be removed ({error})", kept.display()));
    }
    return Ok(());
}

/// Open the pool and remove what one kept folder names.
fn open_and_settle(
    common_dir: &Path,
    kept: &Path,
) -> Result<(), String> {
    let device: OpenedDevice = OpenedDevice::open()?;
    return settle_one(&device, common_dir, kept);
}

/// What:
///  Remove every second clone an add handed over,
///  and answer one line for each.
/// Why:
///  The commit service runs it in its upkeep;
///  one that still will not go stays for the next pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function settleLeftOverComparisonClones(commonDir: string): string[]
/// ```
pub(crate) fn settle_left_over_comparison_clones(common_dir: &Path) -> Vec<String> {
    let folder: PathBuf = home_folder(common_dir).join(LEFT_OVER_FOLDER);
    let Ok(listed) = std::fs::read_dir(folder.as_path()) else {
        return Vec::new();
    };
    let mut lines: Vec<String> = Vec::new();
    for entry in listed.flatten() {
        let kept: PathBuf = entry.path();
        let settled: Result<(), String> = open_and_settle(common_dir, kept.as_path());
        lines.push(match settled {
            Ok(()) => format!("removed the second copy kept in {}", kept.display()),
            Err(reason) => format!("the second copy kept in {} stays: {reason}", kept.display()),
        });
    }
    return lines;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_left_over_comparison_clone_tests.rs"]
mod tests;
