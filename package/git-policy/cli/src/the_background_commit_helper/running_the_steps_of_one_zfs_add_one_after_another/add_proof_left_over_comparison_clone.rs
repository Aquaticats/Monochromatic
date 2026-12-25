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
//! if (handOverASecondCloneThatWillNotGo(device, record)) finishWithGitsOwnCheckout();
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
use super::add_proof_clone_written_record::say;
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
    let _bytes: u64 = std::fs::copy(home.join(binding_name(slot)), kept.join(binding_name(slot)))?;
    return std::fs::rename(
        home.join(compare_clone_name(slot)),
        kept.join(compare_clone_name(slot)),
    );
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
/// The record names no slot,
/// or what is left cannot be kept for the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOverASecondCloneThatWillNotGo(device, record): boolean
/// ```
pub(crate) fn hand_over_a_second_clone_that_will_not_go(
    device: &OpenedDevice,
    record: &BindingRecord,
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
    let Err(reason) = clean_up_compare_clone(
        common_dir.as_path(),
        home.as_path(),
        slot.as_str(),
        record,
        worktrees_parent,
        device,
    ) else {
        return Ok(false);
    };
    keep_for_the_service(home.as_path(), slot.as_str(), record.nonce.as_str())?;
    say(format!(
        "the second copy made to compare `{slot}` could not be removed ({reason}), so the commit service removes it later and this worktree is finished by Git's own checkout"
    )
    .as_str());
    return Ok(true);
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
