//! What:
//!  Proving an unmounted clone's tree before a rollback may destroy it.
//! Why:
//!  A power cut or restart can leave the add's clone unmounted while a person's draft lies in its dataset.
//!  A flushed draft can be only in the dataset's intent log,
//!  which written space does not count and a destroy throws away.
//!  Mounting replays the log,
//!  so an unmounted clone is always mounted at its slot first and then gets the mounted proof.
//!  A clone that cannot be mounted is kept.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! proveAnUnmountedClone(steps); // mount, then run the mounted proof
//! ```

use super::add_proof_unanswered::{
    publish_unanswered_proof,
    receipts_for_this_thread,
    unanswered_proof_line,
};
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentityReading;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::{
    the_mount_at,
    wait_for_the_mount,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::{
    SlotFolderRefusal,
    check_the_slot_folder,
    listed_slot_entries_text,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::write_binding;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    home_folder,
    open_or_create_home,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// What:
///  Mark a `mounted` record as `cloned` once its clone no longer stands at its slot.
/// Why:
///  A rollback unmounts a mounted clone before it may give way before the destroy;
///  the add that takes the claim resumes from the phase the record names,
///  and `cloned` lets it mount the clone again where `mounted` would refuse because no mount stands.
///
/// # Errors
/// The mount table cannot be read,
/// the record folder cannot be opened,
/// or the binding cannot be written.
pub(super) fn the_record_names_an_unmounted_clone(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    record: &mut BindingRecord,
) -> Result<(), String> {
    if record.phase != Phase::Mounted {
        return Ok(());
    }
    let Some(slot_path) = record.slot_path() else {
        return Ok(());
    };
    let mounted: bool = match the_mount_at(slot_path.as_path(), record.clone_dataset.as_str()) {
        Ok(Some(_)) => true,
        Ok(None) => false,
        Err(reason) => return Err(reason),
    };
    if mounted {
        return Ok(());
    }
    record.phase = Phase::Cloned;
    let home: std::fs::File = match open_or_create_home(common_dir) {
        Ok(home) => home,
        Err(error) => {
            return Err(format!(
                "the wrapper's record folder {} cannot be opened ({error})",
                home_path.display()
            ));
        }
    };
    return match write_binding(&home, slot, record) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the add's record cannot be written with the unmounted clone ({error})"
        )),
    };
}

/// What:
///  Mark a `mounted` record as `cloned` once its clone left its slot,
///  before a stop may hand the claim to an add.
/// Why:
///  The add resumes from the phase the record names.
pub(super) fn note_the_clone_left_its_slot(
    common_dir: &Path,
    home_path: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Result<(), StepRefusal> {
    let mut unmounted: BindingRecord = record.clone();
    return the_record_names_an_unmounted_clone(common_dir, home_path, slot, &mut unmounted)
        .map_err(StepRefusal::refused);
}

/// One unmounted clone proof's two steps,
/// named so a control can drive each answer without a pool.
pub(super) trait UnmountedCloneSteps {
    /// Mount the clone at its slot so the kernel replays its intent log.
    fn mount_the_clone_at_its_slot(&mut self) -> Result<(), String>;
    /// Run the same proof a mounted clone gets.
    fn prove_the_mounted_clone(&mut self) -> Result<(), String>;
}

/// What:
///  Mount an unmounted clone and run the proof a mounted clone gets.
/// Why:
///  The mount replays the dataset's intent log,
///  so a draft that written space does not count still reaches the tree before the proof decides.
///
/// # Errors
/// The clone could not be mounted,
/// or the mounted proof kept the tree.
pub(super) fn prove_an_unmounted_clone<S: UnmountedCloneSteps>(
    steps: &mut S
) -> Result<(), String> {
    steps.mount_the_clone_at_its_slot()?;
    return steps.prove_the_mounted_clone();
}

/// What:
///  One unmounted clone mount's steps,
///  named so a control can drive each answer without a pool.
/// Why:
///  The slot is checked before any slot property or mount request is written,
///  and a control must show that a slot holding a person's entries receives no mount request.
///  The sibling trait is `UnmountedCloneSteps`,
///  which names the mount and the proof after it.
pub(super) trait UnmountedCloneMountSteps {
    /// Whether the clone's mount already stands at its slot.
    fn clone_is_already_mounted(&mut self) -> Result<bool, String>;
    /// Refuse a slot folder that holds entries other than what the add itself left there.
    fn refuse_a_slot_that_holds_other_entries(&mut self) -> Result<(), String>;
    /// Write the clone's slot property so the root sweep derives its slot.
    fn set_the_clone_slot_property(&mut self) -> Result<(), String>;
    /// File the clone's durable mount request for the root handler.
    fn request_the_clone_mount(&mut self) -> Result<(), String>;
    /// Wait until the slot shows the clone's own mount.
    fn wait_for_the_clone_mount(&mut self) -> Result<(), String>;
}

/// What:
///  Mount an unmounted clone at its slot unless the slot holds entries the add did not leave.
/// Why:
///  A person can write files into the slot folder while the clone is unmounted,
///  and a mount over them hides them,
///  so the check precedes the property write and the mount request.
///  A clone already mounted is answered without the check,
///  because the folder then shows the clone's own tree and not the underlay.
///
/// # Errors
/// The slot holds entries the add did not leave,
/// the property or request was refused,
/// or the mount did not appear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (steps.isAlreadyMounted()) return;
/// steps.refuseForeignSlotEntries();
/// steps.setSlotProperty(); steps.requestMount(); steps.waitForMount();
/// ```
pub(super) fn mount_the_clone_unless_the_slot_holds_other_entries<S: UnmountedCloneMountSteps>(
    steps: &mut S
) -> Result<(), String> {
    if steps.clone_is_already_mounted()? {
        return Ok(());
    }
    steps.refuse_a_slot_that_holds_other_entries()?;
    steps.set_the_clone_slot_property()?;
    steps.request_the_clone_mount()?;
    steps.wait_for_the_clone_mount()?;
    return Ok(());
}

/// What:
///  The live steps of mounting the add's own clone over its slot folder.
/// Why:
///  One body holds the order the release uses,
///  and the device,
///  record,
///  slot and folder are borrowed from the route.
struct TheUnmountedCloneMount<'a> {
    /// The pool device the slot property and mount request go through.
    device: &'a OpenedDevice,
    /// The record whose pointer the slot may hold and whose nonce the request carries.
    record: &'a BindingRecord,
    /// The slot's name for the clone's slot property.
    slot: &'a str,
    /// The folder the mount would cover.
    slot_path: &'a Path,
}

impl UnmountedCloneMountSteps for TheUnmountedCloneMount<'_> {
    fn clone_is_already_mounted(&mut self) -> Result<bool, String> {
        return the_clone_is_mounted(self.slot_path, self.record);
    }

    fn refuse_a_slot_that_holds_other_entries(&mut self) -> Result<(), String> {
        return refuse_a_slot_that_holds_other_entries(self.slot_path, self.record);
    }

    fn set_the_clone_slot_property(&mut self) -> Result<(), String> {
        return self
            .device
            .set_clone_slot(self.record.clone_dataset.as_str(), self.slot);
    }

    fn request_the_clone_mount(&mut self) -> Result<(), String> {
        return self
            .device
            .request_the_mount(self.record.clone_dataset.as_str(), &self.record.nonce);
    }

    fn wait_for_the_clone_mount(&mut self) -> Result<(), String> {
        if wait_for_the_mount(
            self.slot_path,
            self.record.clone_dataset.as_str(),
            no_mount_notice,
        )
        .is_err()
        {
            let home = match self.record.repository_path() {
                Some(common) => home_folder(common.as_path()),
                None => {
                    return Err(unanswered_proof_line(
                        self.slot,
                        self.slot_path,
                        self.record.clone_dataset.as_str(),
                        self.record.origin_snapshot.as_str(),
                    ));
                }
            };
            let _written: Result<(), String> = publish_unanswered_proof(
                home.as_path(),
                self.slot,
                self.record,
                &receipts_for_this_thread(),
            );
            return Err(unanswered_proof_line(
                self.slot,
                self.slot_path,
                self.record.clone_dataset.as_str(),
                self.record.origin_snapshot.as_str(),
            ));
        }
        return Ok(());
    }
}

/// What:
///  Refuse a slot folder that holds entries other than an empty folder or the expected `.git` pointer.
/// Why:
///  A mount over entries would hide them while the clone stands and leave them unseen in the tree,
///  so the wrapper calls the one contents check the root handler's sweep also calls:
///  nothing,
///  an empty folder,
///  or the one regular `.git` pointer naming this slot's registration,
///  absolute as an older Git wrote it or relative as today's Git writes it.
///  A `.git` link,
///  folder,
///  pipe or another pointer,
///  and any other entry however empty its folder,
///  came from someone else and keeps the clone unmounted.
///
/// # Errors
/// The slot holds entries the add did not leave,
/// or its folder cannot be opened or listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = openFolder(slotPath);
/// checkTheSlotFolder(folder, slotPath, registrationPath, slot); // throws SlotFolderRefusal
/// ```
pub(super) fn refuse_a_slot_that_holds_other_entries(
    slot_path: &Path,
    record: &BindingRecord,
) -> Result<(), String> {
    let folder: std::fs::File = match open_folder(slot_path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            // A slot folder that is gone holds nothing a mount could cover.
            return Ok(());
        }
        Err(error) => {
            return Err(format!(
                "the slot folder {} cannot be opened without following a link ({error}), so the clone {} was not mounted over it and nothing in the folder was changed. Ways forward: make the slot a plain folder holding only what the add left, or name another worktree, then run the add again",
                slot_path.display(),
                record.clone_dataset
            ));
        }
    };
    let slot: String = match record.slot_name() {
        Some(name) => name,
        None => match slot_path.file_name() {
            Some(name) => name.to_string_lossy().into_owned(),
            None => String::new(),
        },
    };
    let expected_registration: PathBuf = match record.registration_path() {
        Some(path) => path,
        None => match record.repository_path() {
            Some(repository) => repository.join("worktrees").join(slot.as_str()),
            None => {
                return Err(format!(
                    "the add's record names no registration, so nothing proves the `.git` entry of the slot folder {} is this add's; the clone {} was not mounted over it and nothing in the folder was changed. Ways forward: inspect the record and the slot, then run the add again",
                    slot_path.display(),
                    record.clone_dataset
                ));
            }
        },
    };
    return match check_the_slot_folder(
        &folder,
        slot_path,
        expected_registration.as_path(),
        slot.as_str(),
    ) {
        Ok(()) => Ok(()),
        Err(SlotFolderRefusal::Unlistable {
            reason,
        }) => Err(format!(
            "the slot folder {} cannot be listed ({reason}), so the clone {} was not mounted over it and nothing in the folder was changed. Ways forward: make the slot readable to this account, or name another worktree, then run the add again",
            slot_path.display(),
            record.clone_dataset
        )),
        Err(SlotFolderRefusal::ForeignEntries {
            names,
            more,
        }) => {
            let text: String = listed_slot_entries_text(names.as_slice(), more);
            Err(format!(
                "the slot folder {} holds {text}, which this add did not leave there (an unmounted clone's add leaves the folder empty or with only its own `.git` pointer), so the clone {} was not mounted over them. Nothing was mounted, overwritten or removed: the folder and everything in it, the clone and its records stay as they are. Ways forward: move those entries out of the folder, then run the add again at that slot; naming another worktree leaves this add as it stands",
                slot_path.display(),
                record.clone_dataset
            ))
        }
        Err(SlotFolderRefusal::Pointer {
            refusal,
        }) => Err(format!(
            "the slot folder {} holds a `.git` this add cannot accept: {}. The clone {} was not mounted over it and nothing in the folder was changed. Ways forward: move that entry out of the folder or let Git write this slot's pointer again, then run the add again at that slot",
            slot_path.display(),
            refusal.message(),
            record.clone_dataset
        )),
    };
}

/// Whether the clone dataset still answers the pool.
pub(super) fn the_clone_stands(
    device: &OpenedDevice,
    record: &BindingRecord,
) -> Result<bool, String> {
    return match device.identity_reading(record.clone_dataset.as_str()) {
        ObjectIdentityReading::Present(_found) => Ok(true),
        ObjectIdentityReading::Absent(_) => Ok(false),
        ObjectIdentityReading::Refused(reason) => Err(reason),
    };
}

/// Whether the clone's mount stands at its slot now.
pub(super) fn the_clone_is_mounted(
    slot_path: &Path,
    record: &BindingRecord,
) -> Result<bool, String> {
    return match the_mount_at(slot_path, record.clone_dataset.as_str()) {
        Ok(found) => Ok(found.is_some()),
        Err(reason) => Err(reason),
    };
}

/// Wait for a mount without writing a notice.
fn no_mount_notice(_elapsed: Duration) {}

/// What:
///  Mount the add's existing clone at its slot the way a normal add does,
///  unless the slot folder holds entries the add did not leave.
/// Why:
///  An unmounted clone needs the mounted proof after its intent log replays,
///  and the root handler attaches it through the slot property and intent a new add writes.
///  A person can write into the unmounted clone's slot folder without knowing a clone lies under it,
///  so the folder is checked before any request is made.
///
/// # Errors
/// The slot holds entries the add did not leave,
/// the pool refused the property or request,
/// or the mount did not appear.
pub(crate) fn mount_the_clone_at_its_slot(
    device: &OpenedDevice,
    record: &BindingRecord,
    slot: &str,
    slot_path: &Path,
) -> Result<(), String> {
    let mut steps: TheUnmountedCloneMount = TheUnmountedCloneMount {
        device,
        record,
        slot,
        slot_path,
    };
    return mount_the_clone_unless_the_slot_holds_other_entries(&mut steps);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_proof_unmounted_clone_tests.rs"]
mod tests;
