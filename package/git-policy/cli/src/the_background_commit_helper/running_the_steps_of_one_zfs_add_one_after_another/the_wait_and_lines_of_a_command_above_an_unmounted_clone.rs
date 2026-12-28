//! What:
//!  The waiting loop of a command whose slot claim another command holds,
//!  the one line each refusal prints,
//!  and entering the mounted folder once the clone is mounted.
//! Why:
//!  The decision stays in `refusing_a_command_above_an_unmounted_clone.rs`,
//!  and these helpers keep each file under the size limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = waitForMountWhileClaimHeld(...);
//! ```

use super::unfinished_add_recovery_slots::Standing;
use super::the_mount_request_and_seams_of_a_command_above_an_unmounted_clone::{
    MountBack,
    MountPresence,
    MountWaitClock,
    UnmountedCloneSeams,
    confirmed_mount_presence,
};
use crate::converting_the_main_checkout::single_owner_claim::BusyOwner;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_slot_folder_contents::listed_slot_entries_text;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::{
    POLL_INTERVAL,
    the_mount_wait,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::whether_the_pool_or_the_root_half_still_works::A_FEW_SECONDS;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options;
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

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
pub(super) fn files_below_mount_line(
    record: &BindingRecord,
    slot: &str,
    slot_path: &Path,
    main: &Path,
    names: &[OsString],
    more: bool,
) -> String {
    let operand: String = operand_after_the_end_of_options(slot.as_bytes());
    let listed: String = listed_slot_entries_text(names, more);
    return format!(
        "the worktree {} is not mounted, and the bare folder below the mount point holds files written there ({listed}). This command did not run there, and no file is lost. Type `git monochromatic-git-policy-cli cancel-worktree-removal {operand}` from {}: it moves those files aside whole and mounts the clone of dataset {}.",
        slot_path.display(),
        main.display(),
        record.clone_dataset
    );
}

/// What:
///  The one line for a worktree that is not mounted,
///  either because another command holds it while a plan that names the clone stands
///  or because the mount did not come back within the bound.
/// Why:
///  A person must know that the command did not run in the bare folder,
///  that no file was lost,
///  and what to type next;
///  every refusal from this rule keeps those words.
pub(super) fn not_mounted_line(
    record: &BindingRecord,
    slot: &str,
    slot_path: &Path,
    main: &Path,
    plan_holder_pid: Option<i64>,
    after_mount: Option<&str>,
) -> String {
    let operand: String = operand_after_the_end_of_options(slot.as_bytes());
    let cause: String = match (plan_holder_pid, after_mount) {
        (Some(pid), _) => format!(
            "Another command (process {pid}) holds this slot while a destruction plan that names the clone stands, so the worktree cannot be mounted until that command ends."
        ),
        (None, Some(reason)) => {
            format!("The mount request did not put the clone back within its bound ({reason}).")
        }
        (None, None) => {
            String::from("The mount request did not put the clone back within its bound.")
        }
    };
    return format!(
        "the worktree {} is not mounted (the clone {} is not attached there, so the slot is the bare folder below the mount point), and no file is lost: the worktree's files stay on dataset {}. This command did not run there. {cause} Type the same command again once the clone is mounted; from {} run `git monochromatic-git-policy-cli doctor` to inspect the slot, and `git monochromatic-git-policy-cli cancel-worktree-removal {operand}` if a removal stands.",
        slot_path.display(),
        record.clone_dataset,
        record.clone_dataset,
        main.display()
    );
}

/// What:
///  The one line for a worktree whose mount state could not be read.
/// Why:
///  A failed reading is never the answer "not mounted",
///  and the person still needs to know that the command did not run,
///  that no file is lost,
///  and what to type next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = mountUnreadableLine(record, slot, slotPath, main, reason);
/// ```
pub(super) fn mount_unreadable_line(
    record: &BindingRecord,
    slot: &str,
    slot_path: &Path,
    main: &Path,
    reason: &str,
) -> String {
    let operand: String = operand_after_the_end_of_options(slot.as_bytes());
    return format!(
        "whether the worktree {} is mounted at its slot could not be read ({reason}), and no file is lost: the worktree's files stay on dataset {}. This command did not run there. Type the same command again; from {} run `git monochromatic-git-policy-cli doctor` to inspect the slot, and `git monochromatic-git-policy-cli cancel-worktree-removal {operand}` if a removal stands.",
        slot_path.display(),
        record.clone_dataset,
        main.display()
    );
}

/// What:
///  The one line for a worktree whose binding record is gone or names another clone once the claim is held.
/// Why:
///  A removal that finished while the command waited destroyed the clone;
///  the command must not ask root for the old clone or leave a request record.
pub(super) fn removed_while_waiting_line(slot_path: &Path) -> String {
    return format!(
        "the worktree {} was removed while the command waited: its binding record is gone or names another clone, so this command did not run there and it asked root for nothing.",
        slot_path.display()
    );
}

/// What:
///  Wait for another command's claim to end or its mount to appear,
///  looking at the mount and the claim at each look.
/// Why:
///  A command that finds another command asking for the same mount goes on once the mount stands,
///  whoever's request it was;
///  a live removal is refused at the second look a second apart,
///  and a claim holder that ends hands the slot over at the next look.
pub(super) fn wait_for_mount_while_claim_held<S: UnmountedCloneSeams>(
    common_dir: &Path,
    slot: &str,
    record: &BindingRecord,
    slot_path: &Path,
    process_start: Option<&Path>,
    seams: &S,
    clock: &dyn MountWaitClock,
) -> Standing {
    let main: &Path = common_dir.parent().unwrap_or(common_dir);
    let bound: Duration = the_mount_wait();
    let started: Duration = clock.now();
    let mut told: bool = false;
    let mut removal_holder: Option<(BusyOwner, Duration)> = None;
    loop {
        match confirmed_mount_presence(seams, slot_path, record.clone_dataset.as_str()) {
            MountPresence::Mounted(device) => {
                return after_the_mount(slot_path, process_start, device, seams);
            }
            MountPresence::ConfirmedAbsent => {}
            MountPresence::Unreadable(reason) => {
                return Standing::Refused(mount_unreadable_line(
                    record,
                    slot,
                    slot_path,
                    main,
                    reason.as_str(),
                ));
            }
        }
        match seams.request_mount_back(common_dir, slot, record, slot_path) {
            Ok(MountBack::Mounted) => {
                return match confirmed_mount_presence(
                    seams,
                    slot_path,
                    record.clone_dataset.as_str(),
                ) {
                    MountPresence::Mounted(device) => {
                        after_the_mount(slot_path, process_start, device, seams)
                    }
                    MountPresence::ConfirmedAbsent => Standing::Refused(not_mounted_line(
                        record,
                        slot,
                        slot_path,
                        main,
                        None,
                        Some("the slot shows no mount after the request answered"),
                    )),
                    MountPresence::Unreadable(reason) => Standing::Refused(mount_unreadable_line(
                        record,
                        slot,
                        slot_path,
                        main,
                        reason.as_str(),
                    )),
                };
            }
            Ok(MountBack::RemovedWhileWaiting) => {
                return Standing::Refused(removed_while_waiting_line(slot_path));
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
            Ok(MountBack::Unreadable(reason)) => {
                return Standing::Refused(mount_unreadable_line(
                    record,
                    slot,
                    slot_path,
                    main,
                    reason.as_str(),
                ));
            }
            Ok(MountBack::ClaimHeldByAnother(now_owner)) => {
                let now: Duration = clock.now();
                let removal: bool = match seams.holder_is_a_removal(common_dir, record, slot_path) {
                    Ok(found) => found,
                    Err(_reason) => true,
                };
                if removal {
                    let same_holder: bool = match &removal_holder {
                        Some((seen, _seen_at)) => {
                            seen.pid == now_owner.pid && seen.path == now_owner.path
                        }
                        None => false,
                    };
                    let seen_long_enough: bool = match &removal_holder {
                        Some((_seen, seen_at)) => {
                            now.saturating_sub(*seen_at) >= Duration::from_secs(1)
                        }
                        None => false,
                    };
                    if same_holder && seen_long_enough {
                        return Standing::Refused(not_mounted_line(
                            record,
                            slot,
                            slot_path,
                            main,
                            Some(now_owner.pid),
                            None,
                        ));
                    }
                    if !same_holder {
                        removal_holder = Some((now_owner.clone(), now));
                    }
                } else {
                    removal_holder = None;
                }
                let elapsed: Duration = clock.now().saturating_sub(started);
                if elapsed >= bound {
                    let reason: String = format!(
                        "another command (process {}) is working on this worktree, and the worktree was not mounted within {} seconds",
                        now_owner.pid,
                        bound.as_secs()
                    );
                    return Standing::Refused(not_mounted_line(
                        record,
                        slot,
                        slot_path,
                        main,
                        None,
                        Some(reason.as_str()),
                    ));
                }
                if elapsed >= A_FEW_SECONDS && !told {
                    told = true;
                    let line: String = format!(
                        "this command waits until the worktree {} is mounted again: another command (process {}) is working on it",
                        slot_path.display(),
                        now_owner.pid
                    );
                    seams.note_waiting(line.as_str());
                }
                clock.sleep(POLL_INTERVAL.min(bound.saturating_sub(elapsed)));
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
    }
}

/// What:
///  What a command does once the clone's mount stands at its slot.
/// Why:
///  A shell left in the bare folder must enter the mounted tree;
///  a command already on the mounted tree,
///  or outside the slot,
///  goes on unchanged.
pub(super) fn after_the_mount<S: UnmountedCloneSeams>(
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
