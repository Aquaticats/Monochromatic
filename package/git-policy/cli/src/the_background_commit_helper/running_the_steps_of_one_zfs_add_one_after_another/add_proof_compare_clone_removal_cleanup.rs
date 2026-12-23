//! What:
//!  The cleanup one whole removal asks for,
//!  finding the add's compare-clone record by the slot and running the same cleanup the proof runs.
//! Why:
//!  A comparison clone is a clone of the origin snapshot a removal destroys,
//!  and the binding that names the slot is the parent the private recovery slot sits under,
//!  so this adapter is the one place that reads that binding and opens the device for the removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function clearTheCompareCloneBeforeARemoval(commonDir, slot) { ... }
//! ```

use super::add_proof_compare_clone_cleanup::clean_up_compare_clone;
use super::add_proof_compare_clone_record::compare_clone_name;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::read_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Clear the comparison clone recorded for one slot before a removal changes anything.
/// Why:
///  The removal's seam carries a plain function so its public entry point names no add type,
///  and this function checks for the compare record first so an ordinary removal opens no device.
///
/// # Errors
/// The compare record cannot be examined or read,
/// the slot has no binding record the comparison can be checked against,
/// the device cannot be opened,
/// or the comparison clone or one of its records cannot be removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearTheCompareCloneBeforeARemoval(commonDir: string, slot: string): Result<void, string>;
/// ```
pub(crate) fn clear_the_compare_clone_before_a_removal(
    common_dir: &Path,
    slot: &str,
) -> Result<(), String> {
    let home: PathBuf = home_folder(common_dir);
    let record_path: PathBuf = home.join(compare_clone_name(slot));
    match std::fs::symlink_metadata(record_path.as_path()) {
        Ok(_found) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "the compare-clone record {} cannot be examined ({error}), so this removal cannot tell whether a comparison clone stands",
                record_path.display()
            ));
        }
    }
    let record = match read_binding(home.as_path(), slot) {
        Ok(found) => found,
        Err(refusal) => {
            return Err(format!(
                "the binding record under `{slot}` cannot be read, so the comparison clone cannot be checked against it: {}",
                refusal.message(home.join(binding_name(slot)).as_path())
            ));
        }
    };
    let Some(slot_path) = record.slot_path() else {
        return Err(format!(
            "the binding record under `{slot}` names no slot path, so the recovery slot folder the comparison clone mounts at cannot be found"
        ));
    };
    let Some(worktrees_parent) = slot_path.parent() else {
        return Err(format!(
            "the slot path {} has no parent folder, so the recovery slot folder the comparison clone mounts at cannot be found",
            slot_path.display()
        ));
    };
    let device: OpenedDevice = match OpenedDevice::open() {
        Ok(device) => device,
        Err(reason) => {
            return Err(format!(
                "the comparison clone of `{slot}` needs the pool to clear it, and {reason}"
            ));
        }
    };
    return clean_up_compare_clone(
        common_dir,
        home.as_path(),
        slot,
        &record,
        worktrees_parent,
        &device,
    );
}
