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
//!  so an ordinary checkout with no record
//!  opens nothing more here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = standingAtAnUnmountedClone(common, slot, record, slotPath, processStart, seams);
//! ```

use super::unfinished_add_recovery_slots::Standing;
pub(super) use super::the_mount_request_and_seams_of_a_command_above_an_unmounted_clone::LiveTheUnmountedClone;
use super::the_mount_request_and_seams_of_a_command_above_an_unmounted_clone::{
    MountBack,
    UnmountedCloneSeams,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_slot_folder_contents::listed_slot_entries_text;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// Whether a process's working folder path lies at or below a slot path.
fn lies_in_slot(
    process_start: &Path,
    slot_path: &Path,
) -> bool {
    let lexical_start: PathBuf =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lexical_path_resolution::the_lexical_path(process_start);
    let lexical_slot: PathBuf =
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lexical_path_resolution::the_lexical_path(slot_path);
    if lexical_start.starts_with(lexical_slot.as_path()) {
        return true;
    }
    let canonical_start: Option<PathBuf> = std::fs::canonicalize(process_start).ok();
    let canonical_slot: Option<PathBuf> = std::fs::canonicalize(slot_path).ok();
    return match (canonical_start, canonical_slot) {
        (Some(start), Some(slot)) => start.starts_with(slot.as_path()),
        _other => false,
    };
}

/// What:
///  The line for a bare folder below the mount that holds files a program wrote there.
/// Why:
///  The root handler refuses to mount over them,
///  and the person must know none is lost and that cancel-worktree-removal moves them aside whole.
fn files_below_mount_line(
    record: &BindingRecord,
    slot_path: &Path,
    main: &Path,
    names: &[OsString],
    more: bool,
) -> String {
    let operand: String =
        operand_after_the_end_of_options(slot_path.as_os_str().as_encoded_bytes());
    let listed: String = listed_slot_entries_text(names, more);
    return format!(
        "the worktree {} is not mounted, and the bare folder below the mount point holds files written there ({listed}); none is lost: no file is lost. This command did not run there. Type `git monochromatic-git-policy-cli cancel-worktree-removal -- {operand}` from {} to move those files aside whole and mount the clone of dataset {}.",
        slot_path.display(),
        main.display(),
        record.clone_dataset
    );
}

/// What:
///  The one line for a worktree that is not mounted,
///  either because a live removal holds it
///  or because the mount did not come back within the bound.
/// Why:
///  A person must know that the command did not run in the bare folder,
///  that no file was lost,
///  and what to type next;
///  every refusal from this rule keeps those words.
fn not_mounted_line(
    record: &BindingRecord,
    slot_path: &Path,
    main: &Path,
    live_removal_pid: Option<i64>,
    after_mount: Option<&str>,
) -> String {
    let operand: String =
        operand_after_the_end_of_options(slot_path.as_os_str().as_encoded_bytes());
    let cause: String = match (live_removal_pid, after_mount) {
        (Some(pid), _) => format!(
            "A live removal (process {pid}) holds this slot now, so wait for it to end before typing the command again."
        ),
        (None, Some(reason)) => {
            format!("The mount request did not put the clone back within its bound ({reason}).")
        }
        (None, None) => {
            String::from("The mount request did not put the clone back within its bound.")
        }
    };
    return format!(
        "the worktree {} is not mounted (the clone {} is not attached there, so the slot is the bare folder below the mount point), and no file is lost: the worktree's files stay on dataset {}. This command did not run there. {cause} Type the same command again once the clone is mounted; from {} run `git monochromatic-git-policy-cli doctor` to inspect the slot, and `git monochromatic-git-policy-cli cancel-worktree-removal -- {operand}` if a removal stands.",
        slot_path.display(),
        record.clone_dataset,
        record.clone_dataset,
        main.display()
    );
}

/// What:
///  What a command in the folder of a filled clone whose mount is gone is told.
/// Why:
///  The order is the rule's:
///  a mounted clone runs as usual;
///  an unmounted one with a live removal is refused at once;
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
    let main: &Path = common_dir.parent().unwrap_or(common_dir);
    let mounted_device: Option<u64> =
        match seams.mount_device(slot_path, record.clone_dataset.as_str()) {
            Ok(device) => device,
            Err(_reason) => {
                return Standing::Refused(not_mounted_line(
                    record,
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
            return Standing::Refused(files_below_mount_line(
                record,
                slot_path,
                main,
                names.as_slice(),
                more,
            ));
        }
        Err(reason) => {
            return Standing::Refused(not_mounted_line(
                record,
                slot_path,
                main,
                None,
                Some(reason.as_str()),
            ));
        }
    }
    match seams.request_mount_back(common_dir, slot, record, slot_path) {
        Ok(MountBack::Mounted) => {}
        Ok(MountBack::ClaimHeldByAnother(owner)) => {
            match seams.wait_for_mount_back(slot_path, record) {
                Ok(Some(device)) => {
                    return after_the_mount(slot_path, process_start, device, seams);
                }
                Ok(None) => {
                    let removal: bool =
                        match seams.holder_is_a_removal(common_dir, record, slot_path) {
                            Ok(found) => found,
                            Err(_reason) => true,
                        };
                    if removal {
                        return Standing::Refused(not_mounted_line(
                            record,
                            slot_path,
                            main,
                            Some(owner.pid),
                            None,
                        ));
                    }
                    let reason: String = format!(
                        "another command (process {}) holds the slot's claim asking for its mount, and no mount appeared within the wait",
                        owner.pid
                    );
                    return Standing::Refused(not_mounted_line(
                        record,
                        slot_path,
                        main,
                        None,
                        Some(reason.as_str()),
                    ));
                }
                Err(reason) => {
                    return Standing::Refused(not_mounted_line(
                        record,
                        slot_path,
                        main,
                        None,
                        Some(reason.as_str()),
                    ));
                }
            }
        }
        Ok(MountBack::Failed(reason)) => {
            return Standing::Refused(not_mounted_line(
                record,
                slot_path,
                main,
                None,
                Some(reason.as_str()),
            ));
        }
        Err(reason) => {
            return Standing::Refused(not_mounted_line(
                record,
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
                slot_path,
                main,
                None,
                Some("the slot still shows no mount after the request answered"),
            ));
        }
        Err(_reason) => {
            return Standing::Refused(not_mounted_line(
                record,
                slot_path,
                main,
                None,
                Some("the slot's mount could not be read after the request answered"),
            ));
        }
    }
}

/// What:
///  What a command does once the clone's mount stands at its slot.
/// Why:
///  A shell left in the bare folder must enter the mounted tree;
///  a command already on the mounted tree,
///  or outside the slot,
///  goes on unchanged.
fn after_the_mount<S: UnmountedCloneSeams>(
    slot_path: &Path,
    process_start: Option<&Path>,
    device: u64,
    seams: &S,
) -> Standing {
    if let Some(start) = process_start
        && lies_in_slot(start, slot_path)
    {
        match seams.process_is_in_mounted_tree(start, device) {
            Ok(true) => {}
            Ok(false) => {
                if let Err(reason) = seams.enter_mounted(start) {
                    return Standing::Refused(format!(
                        "the worktree {} is mounted now, and no file is lost, but this command's working folder {} still stood in the bare folder and could not be entered in the mounted worktree ({reason}), so this command did not run. Type the same command again from the worktree's top folder {}.",
                        slot_path.display(),
                        start.display(),
                        slot_path.display()
                    ));
                }
            }
            Err(reason) => {
                return Standing::Refused(format!(
                    "the worktree {} is mounted now, and no file is lost, but whether this command's working folder {} stands in the mounted tree could not be read ({reason}), so this command did not run. Type the same command again from the worktree's top folder {}.",
                    slot_path.display(),
                    start.display(),
                    slot_path.display()
                ));
            }
        }
    }
    return Standing::Usual;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "refusing_a_command_above_an_unmounted_clone_tests.rs"]
mod tests;
