//! What:
//!  The two independent readings that answer whether a filled clone is mounted at its slot,
//!  the seam trait a command above an unmounted clone asks,
//!  and what asking for the mount back came to.
//! Why:
//!  A mount table read while other mounts come and go can omit a mount that is attached,
//!  so a failed reading is never the answer "not mounted",
//!  and a reading that says "not mounted" is confirmed by a second,
//!  independent one
//!  before a command is refused or a mount is asked for.
//!  One mounted reading ends the question with no second reading,
//!  so an ordinary Git command in a mounted worktree pays no extra system call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const presence = confirmedMountPresence(seams, slotPath, cloneDataset);
//! ```

use crate::converting_the_main_checkout::single_owner_claim::BusyOwner;
use crate::making_and_mounting_a_worktree_clone::reading_the_datasets_zfs_mounts::mounted_dataset_instance::{
    LiveMountedDatasets,
    MountedDatasets,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::mount_descriptor_read::read_the_mount;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

/// What:
///  What asking for the mount back came to.
/// Why:
///  A command that finds another command's claim waits for the mount without writing a request,
///  and a command that finds a live removal does not write over its request either.
#[derive(Clone, Debug)]
pub(super) enum MountBack {
    /// The clone is mounted at its slot now.
    Mounted,
    /// Another live process holds the slot's claim.
    ClaimHeldByAnother(BusyOwner),
    /// The binding record is gone or names another clone,
    /// so the worktree was removed while the command waited.
    RemovedWhileWaiting,
    /// The request was made and the mount did not come back within the wait.
    Failed(String),
    /// Whether the clone is mounted could not be read.
    Unreadable(String),
}

/// What:
///  What two independent readings of the clone's mount settled on.
/// Why:
///  A failed reading is never the answer "not mounted",
///  and a reading that says "not mounted" is confirmed by a second,
///  independent one
///  before a command is refused or a mount is asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MountPresence = { kind: 'mounted'; device: number } | { kind: 'confirmed-absent' } | { kind: 'unreadable'; reason: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(super) enum MountPresence {
    /// The clone's mount stands at the slot.
    Mounted(u64),
    /// Two independent readings both found no clone mount at the slot.
    ConfirmedAbsent,
    /// A reading failed,
    /// and the answer is not "not mounted".
    Unreadable(String),
}

/// What:
///  The clock and pause the wait for another command's mount uses.
/// Why:
///  A control measures the wait with its own clock and never sleeps.
pub(super) trait MountWaitClock {
    /// The elapsed time since the wait began,
    /// or a steady reading the control advances.
    fn now(&self) -> Duration;
    /// Pause the wait for the given duration,
    /// or advance a control's clock.
    fn sleep(
        &self,
        duration: Duration,
    );
}

/// What:
///  The release clock over monotonic time.
/// Why:
///  The wait ends at the protocol's bound and pauses between looks.
pub(super) struct LiveMountWaitClock {
    started: Instant,
}

impl LiveMountWaitClock {
    /// A clock whose zero is now.
    pub(super) fn start() -> LiveMountWaitClock {
        return LiveMountWaitClock {
            started: Instant::now(),
        };
    }
}

impl MountWaitClock for LiveMountWaitClock {
    fn now(&self) -> Duration {
        return self.started.elapsed();
    }

    fn sleep(
        &self,
        duration: Duration,
    ) {
        std::thread::sleep(duration);
    }
}

/// What:
///  The machine answers this rule reads.
/// Why:
///  A control shows every branch without a pool,
///  a mount table or a claim file,
///  and the release reads the same seams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface UnmountedCloneSeams { mountStands; liveOwner; requestMountBack; enterMounted }
/// ```
pub(super) trait UnmountedCloneSeams {
    /// The device of the clone's own mount at the slot,
    /// when it stands there.
    fn mount_device(
        &self,
        slot_path: &Path,
        clone_dataset: &str,
    ) -> Result<Option<u64>, String>;
    /// The same question through a second,
    /// independent reading.
    fn confirm_mount_device(
        &self,
        slot_path: &Path,
        clone_dataset: &str,
    ) -> Result<Option<u64>, String>;
    /// Whether this process's working folder is already on that mounted device.
    fn process_is_in_mounted_tree(
        &self,
        process_start: &Path,
        mounted_device: u64,
    ) -> Result<bool, String>;
    /// Ask the root handler for the mount back while holding the slot's claim,
    /// or answer the live owner that holds it.
    fn request_mount_back(
        &self,
        common_dir: &Path,
        slot: &str,
        record: &BindingRecord,
        slot_path: &Path,
    ) -> Result<MountBack, String>;
    /// Whether the live claim owner is a removal.
    fn holder_is_a_removal(
        &self,
        common_dir: &Path,
        record: &BindingRecord,
        slot_path: &Path,
    ) -> Result<bool, String>;
    /// The entries inside the bare folder besides its `.git` pointer.
    fn files_besides_git(
        &self,
        slot_path: &Path,
    ) -> Result<Option<(Vec<std::ffi::OsString>, bool)>, String>;
    /// Report in one line what a wait for another command's mount waits for.
    fn note_waiting(
        &self,
        _line: &str,
    ) {
    }
    /// Move this process into the mounted worktree so its relative names reach the clone.
    fn enter_mounted(
        &self,
        process_start: &Path,
    ) -> Result<(), String>;
}

/// What:
///  Read whether the clone is mounted,
///  confirming any "not mounted" with a second,
///  independent reading.
/// Why:
///  A mount table read while other mounts come and go can omit a mount that is attached,
///  so one failed or "not mounted" reading may be a table omission rather than fact.
///  One mounted reading ends the question with no second reading;
///  two absent readings confirm absence;
///  a failed reading is never turned into "not mounted".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const presence = confirmedMountPresence(seams, slotPath, cloneDataset);
/// ```
pub(super) fn confirmed_mount_presence<S: UnmountedCloneSeams + ?Sized>(
    seams: &S,
    slot_path: &Path,
    clone_dataset: &str,
) -> MountPresence {
    match seams.mount_device(slot_path, clone_dataset) {
        Ok(Some(device)) => return MountPresence::Mounted(device),
        Ok(None) => match seams.confirm_mount_device(slot_path, clone_dataset) {
            Ok(Some(device)) => return MountPresence::Mounted(device),
            Ok(None) => return MountPresence::ConfirmedAbsent,
            Err(reason) => return MountPresence::Unreadable(reason),
        },
        Err(first) => match seams.confirm_mount_device(slot_path, clone_dataset) {
            Ok(Some(device)) => return MountPresence::Mounted(device),
            Ok(None) => {
                return MountPresence::Unreadable(format!(
                    "{first}; the independent reading found no clone mount at the slot, and a failed reading is no confirmation of absence"
                ));
            }
            Err(second) => {
                return MountPresence::Unreadable(format!(
                    "{first}; the independent reading also failed: {second}"
                ));
            }
        },
    }
}

/// What:
///  The clone's mount read through the kernel's one-mount call,
///  without the mount table.
/// Why:
///  The mount table can omit an attached mount while other mounts come and go,
///  so the confirming reading asks the kernel about this folder's own mount by its unique number.
///  A kernel that cannot answer falls back to a fresh path walk over the live table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const device = independentMountDevice(slotPath, cloneDataset);
/// ```
pub(super) fn independent_mount_device(
    slot_path: &Path,
    clone_dataset: &str,
) -> Result<Option<u64>, String> {
    use std::os::unix::fs::MetadataExt as _;
    let folder: std::fs::File = match std::fs::File::open(slot_path) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(format!(
                "the slot {} cannot be opened ({error})",
                slot_path.display()
            ));
        }
    };
    match read_the_mount(&folder) {
        Ok(facts) => {
            if facts.filesystem_type != "zfs" || facts.mount_point != slot_path {
                return Ok(None);
            }
            match facts.source {
                Some(source) if source == clone_dataset => {
                    let metadata: std::fs::Metadata = folder.metadata().map_err(|error| {
                        return format!(
                            "the slot {} cannot be examined ({error})",
                            slot_path.display()
                        );
                    })?;
                    return Ok(Some(metadata.dev()));
                }
                Some(_other) => return Ok(None),
                None => return independent_mount_device_from_table(slot_path, clone_dataset),
            }
        }
        Err(_failure) => return independent_mount_device_from_table(slot_path, clone_dataset),
    }
}

/// What:
///  The clone's mount read by a fresh path walk over the live mount table.
/// Why:
///  A kernel without `statmount(2)` or without its source field still needs a second reading,
///  and this one resolves the slot path and walks the mount tree anew rather than looking up one descriptor's number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const device = independentMountDeviceFromTable(slotPath, cloneDataset);
/// ```
fn independent_mount_device_from_table(
    slot_path: &Path,
    clone_dataset: &str,
) -> Result<Option<u64>, String> {
    use std::os::unix::fs::MetadataExt as _;
    let mounts: LiveMountedDatasets = LiveMountedDatasets;
    let holding = mounts.mount_holding(slot_path)?;
    let Some(facts) = holding else {
        return Ok(None);
    };
    if facts.filesystem_type != "zfs"
        || facts.dataset.as_deref() != Some(clone_dataset)
        || facts.mount_point != slot_path
    {
        return Ok(None);
    }
    let metadata: std::fs::Metadata = std::fs::metadata(slot_path).map_err(|error| {
        return format!(
            "the slot {} cannot be examined ({error})",
            slot_path.display()
        );
    })?;
    return Ok(Some(metadata.dev()));
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "confirming_the_mount_of_a_command_above_an_unmounted_clone_tests.rs"]
mod tests;
