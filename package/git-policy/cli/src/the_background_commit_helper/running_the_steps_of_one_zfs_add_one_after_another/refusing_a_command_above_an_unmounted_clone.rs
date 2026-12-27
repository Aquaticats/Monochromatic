//! What:
//!  Whether a Git command typed in the folder of a clone that is not mounted may run,
//!  asking the root handler for the mount back first,
//!  waiting for it with a bound,
//!  and refusing in one line when it cannot come back or a live removal holds the slot.
//! Why:
//!  A finished clone that is unmounted leaves the bare folder below its mount point,
//!  holding the underlay pointer and anything a person or another command wrote there.
//!  Git run in that folder would read and write the bare folder as the worktree,
//!  and the next mount would hide or lose that work (the incident of 2026-12-26).
//!  A mounted clone is answered by one look at its mount,
//!  so an ordinary checkout with no record opens nothing more here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = standingAtAnUnmountedClone(common, slot, record, slotPath, processStart, seams);
//! ```

use super::unfinished_add_recovery_slots::Standing;
pub(super) use super::the_mount_request_and_seams_of_a_command_above_an_unmounted_clone::LiveTheUnmountedClone;
use super::the_mount_request_and_seams_of_a_command_above_an_unmounted_clone::{
    LiveMountWaitClock,
    MountBack,
    MountWaitClock,
    UnmountedCloneSeams,
};
use super::the_wait_and_lines_of_a_command_above_an_unmounted_clone::{
    after_the_mount,
    files_below_mount_line,
    not_mounted_line,
    removed_while_waiting_line,
    wait_for_mount_while_claim_held,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::path::Path;

/// What:
///  What a command in the folder of a filled clone whose mount is gone is told.
/// Why:
///  The order is the rule's:
///  a mounted clone runs as usual;
///  an unmounted one with a live removal is refused within a second;
///  otherwise it asks for the mount back,
///  waits within the protocol's bound,
///  and runs only once the mount stands and this process has entered it.
pub(super) fn standing_at_an_unmounted_clone<S: UnmountedCloneSeams>(
    common_dir: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
    process_start: Option<&Path>,
    seams: &S,
) -> Standing {
    let clock: LiveMountWaitClock = LiveMountWaitClock::start();
    return standing_at_an_unmounted_clone_with_clock(
        common_dir,
        slot,
        record,
        slot_path,
        process_start,
        seams,
        &clock,
    );
}

/// What:
///  The same standing over a caller's clock.
/// Why:
///  A control measures the wait without sleeping.
pub(super) fn standing_at_an_unmounted_clone_with_clock<S: UnmountedCloneSeams>(
    common_dir: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
    process_start: Option<&Path>,
    seams: &S,
    clock: &dyn MountWaitClock,
) -> Standing {
    let main: &Path = common_dir.parent().unwrap_or(common_dir);
    let mounted_device: Option<u64> =
        match seams.mount_device(slot_path, record.clone_dataset.as_str()) {
            Ok(device) => device,
            Err(_reason) => {
                return Standing::Refused(not_mounted_line(
                    record,
                    slot,
                    slot_path,
                    main,
                    None,
                    Some("whether the clone is mounted at its slot could not be read"),
                ));
            }
        };
    if let Some(device) = mounted_device {
        return after_the_mount(slot_path, process_start, device, seams);
    }
    match seams.files_besides_git(slot_path) {
        Ok(None) => {}
        Ok(Some((names, more))) => {
            match seams.mount_device(slot_path, record.clone_dataset.as_str()) {
                Ok(Some(device)) => {
                    return after_the_mount(slot_path, process_start, device, seams);
                }
                Ok(None) => {
                    return Standing::Refused(files_below_mount_line(
                        record,
                        slot,
                        slot_path,
                        main,
                        names.as_slice(),
                        more,
                    ));
                }
                Err(_reason) => {
                    return Standing::Refused(not_mounted_line(
                        record,
                        slot,
                        slot_path,
                        main,
                        None,
                        Some("whether the clone is mounted at its slot could not be read"),
                    ));
                }
            }
        }
        Err(reason) => {
            return Standing::Refused(not_mounted_line(
                record,
                slot,
                slot_path,
                main,
                None,
                Some(reason.as_str()),
            ));
        }
    }
    match seams.request_mount_back(common_dir, slot, record, slot_path) {
        Ok(MountBack::Mounted) => {}
        Ok(MountBack::RemovedWhileWaiting) => {
            return Standing::Refused(removed_while_waiting_line(slot_path));
        }
        Ok(MountBack::ClaimHeldByAnother(_owner)) => {
            return wait_for_mount_while_claim_held(
                common_dir,
                slot,
                record,
                slot_path,
                process_start,
                seams,
                clock,
            );
        }
        Ok(MountBack::Failed(reason)) => {
            return Standing::Refused(not_mounted_line(
                record,
                slot,
                slot_path,
                main,
                None,
                Some(reason.as_str()),
            ));
        }
        Err(reason) => {
            return Standing::Refused(not_mounted_line(
                record,
                slot,
                slot_path,
                main,
                None,
                Some(reason.as_str()),
            ));
        }
    }
    match seams.mount_device(slot_path, record.clone_dataset.as_str()) {
        Ok(Some(device)) => {
            return after_the_mount(slot_path, process_start, device, seams);
        }
        Ok(None) => {
            return Standing::Refused(not_mounted_line(
                record,
                slot,
                slot_path,
                main,
                None,
                Some("the slot still shows no mount after the request answered"),
            ));
        }
        Err(_reason) => {
            return Standing::Refused(not_mounted_line(
                record,
                slot,
                slot_path,
                main,
                None,
                Some("the slot's mount could not be read after the request answered"),
            ));
        }
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "refusing_a_command_above_an_unmounted_clone_tests.rs"]
mod tests;
