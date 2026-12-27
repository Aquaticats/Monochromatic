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
use crate::converting_the_main_checkout::single_owner_claim::{
    BusyOwner,
    live_owner_of,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    claim_prefix,
    home_folder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_reversing_request::{
    ExpectedMount,
    LiveTheMountRequest,
    TheMountRequest,
    the_reversing_intent,
    verify_the_mount_answer,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options;
use std::path::{
    Path,
    PathBuf,
};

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
    /// Whether this process's working folder is already on that mounted device.
    fn process_is_in_mounted_tree(
        &self,
        process_start: &Path,
        mounted_device: u64,
    ) -> Result<bool, String>;
    /// The live process holding the slot's claim,
    /// if one does.
    fn live_owner(
        &self,
        common_dir: &Path,
        slot: &str,
    ) -> Result<Option<BusyOwner>, String>;
    /// Take a standing plan that witnessed nothing out of effect before the mount.
    fn take_out_a_standing_plan(
        &self,
        common_dir: &Path,
        slot: &str,
        record: &BindingRecord,
    ) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_plan_it_leaves::PlanWithoutLoss, String>;
    /// Ask the root handler for the mount back and wait with its bound.
    fn request_mount_back(
        &self,
        common_dir: &Path,
        record: &BindingRecord,
        slot_path: &Path,
    ) -> Result<(), String>;
    /// Move this process into the mounted worktree so its relative names reach the clone.
    fn enter_mounted(
        &self,
        process_start: &Path,
    ) -> Result<(), String>;
}

/// What:
///  The release answers over this machine.
/// Why:
///  One value keeps the trait's live arms together,
///  and the controls never reach them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = new LiveTheUnmountedClone();
/// ```
pub(super) struct LiveTheUnmountedClone;

impl UnmountedCloneSeams for LiveTheUnmountedClone {
    fn mount_device(
        &self,
        slot_path: &Path,
        clone_dataset: &str,
    ) -> Result<Option<u64>, String> {
        return the_mount_at(slot_path, clone_dataset)
            .map(|found| return found.map(|mount| return mount.device));
    }

    fn process_is_in_mounted_tree(
        &self,
        _process_start: &Path,
        mounted_device: u64,
    ) -> Result<bool, String> {
        use std::os::unix::fs::MetadataExt as _;
        let here: std::fs::Metadata = std::fs::metadata(".").map_err(|error| {
            return format!("this process's working folder cannot be examined ({error})");
        })?;
        return Ok(here.dev() == mounted_device);
    }

    fn live_owner(
        &self,
        common_dir: &Path,
        slot: &str,
    ) -> Result<Option<BusyOwner>, String> {
        return live_owner_of(
            home_folder(common_dir).as_path(),
            claim_prefix(slot).as_os_str(),
        )
        .map_err(|error| return format!("{error:?}"));
    }

    fn take_out_a_standing_plan(
        &self,
        common_dir: &Path,
        slot: &str,
        record: &BindingRecord,
    ) -> Result<crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_plan_it_leaves::PlanWithoutLoss, String>{
        use crate::removing_a_worktree_clone_and_settling_what_it_leaves::cancelling_a_zfs_clone_removal::the_plan_it_leaves::{
            PlanWithoutLoss,
            take_out_a_plan_that_witnessed_nothing,
        };
        use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_slot_claim::take_the_removals_claim;
        let Some(clone_guid) = record.clone_guid else {
            return Err(String::from("the record names no clone GUID"));
        };
        let _claim =
            take_the_removals_claim(common_dir, slot).map_err(|stop| return stop.message())?;
        let outcome = take_out_a_plan_that_witnessed_nothing(common_dir, clone_guid)?;
        if outcome == PlanWithoutLoss::Kept {
            return Err(format!(
                "a destruction plan for this clone records a lost snapshot and still stands, so this command does not mount the clone back over the bare folder; from the main checkout run `git monochromatic-git-policy-cli cancel-worktree-removal -- {slot}` to mount it back and inspect it, or finish the removal"
            ));
        }
        return Ok(outcome);
    }

    fn request_mount_back(
        &self,
        common_dir: &Path,
        record: &BindingRecord,
        slot_path: &Path,
    ) -> Result<(), String> {
        let Some(clone_guid) = record.clone_guid else {
            return Err(String::from("the record names no clone GUID"));
        };
        let request: LiveTheMountRequest =
            LiveTheMountRequest::open(common_dir, record.clone_dataset.as_str(), clone_guid)
                .map_err(|refusal| return refusal.message())?;
        let intent = the_reversing_intent().map_err(|refusal| return refusal.message())?;
        let answer = request
            .request_the_mount(&intent)
            .map_err(|refusal| return refusal.message())?;
        let expected: ExpectedMount = ExpectedMount {
            clone_guid,
            clone_dataset: record.clone_dataset.clone(),
            slot_path: slot_path.to_path_buf(),
            nonce: intent.nonce.clone(),
        };
        verify_the_mount_answer(&answer, &expected).map_err(|refusal| return refusal.message())?;
        return match the_mount_at(slot_path, record.clone_dataset.as_str())? {
            Some(_mounted) => Ok(()),
            None => Err(String::from("the slot still shows no mount")),
        };
    }

    fn enter_mounted(
        &self,
        process_start: &Path,
    ) -> Result<(), String> {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt as _;
        let path: CString = match CString::new(process_start.as_os_str().as_bytes()) {
            Ok(path) => path,
            Err(_nul) => {
                return Err(format!(
                    "the working folder {} holds a zero byte",
                    process_start.display()
                ));
            }
        };
        // SAFETY: `path` is a NUL-terminated string of this call's own stack and names the folder this process is
        //  already in, now resolved again through the mount; `chdir` reads it and moves only this command's process.
        if unsafe { libc::chdir(path.as_ptr()) } != 0 {
            return Err(format!(
                "the working folder {} could not be entered after the mount ({})",
                process_start.display(),
                std::io::Error::last_os_error()
            ));
        }
        return Ok(());
    }
}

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
    let owner: Option<BusyOwner> = match seams.live_owner(common_dir, slot) {
        Ok(owner) => owner,
        Err(_reason) => {
            return Standing::Refused(not_mounted_line(
                record,
                slot_path,
                main,
                None,
                Some("whether a live removal holds the slot could not be read"),
            ));
        }
    };
    if let Some(live) = owner {
        return Standing::Refused(not_mounted_line(
            record,
            slot_path,
            main,
            Some(live.pid),
            None,
        ));
    }
    if let Err(reason) = seams.take_out_a_standing_plan(common_dir, slot, record) {
        return Standing::Refused(not_mounted_line(
            record,
            slot_path,
            main,
            None,
            Some(reason.as_str()),
        ));
    }
    if let Err(reason) = seams.request_mount_back(common_dir, record, slot_path) {
        return Standing::Refused(not_mounted_line(
            record,
            slot_path,
            main,
            None,
            Some(reason.as_str()),
        ));
    }
    match seams.mount_device(slot_path, record.clone_dataset.as_str()) {
        Ok(Some(_device)) => {}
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
    if let Some(start) = process_start
        && lies_in_slot(start, slot_path)
        && let Err(reason) = seams.enter_mounted(start)
    {
        return Standing::Refused(format!(
            "the worktree {} is mounted now, and no file is lost, but this command's working folder {} could not be entered in the mounted worktree ({reason}), so this command did not run. Type the same command again from the worktree's top folder {}.",
            slot_path.display(),
            start.display(),
            slot_path.display()
        ));
    }
    return Standing::Usual;
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "refusing_a_command_above_an_unmounted_clone_tests.rs"]
mod tests;
