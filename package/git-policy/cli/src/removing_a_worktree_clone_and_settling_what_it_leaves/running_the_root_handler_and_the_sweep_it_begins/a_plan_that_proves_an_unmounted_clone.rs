//! What:
//!  Whether the account's own destruction plan proves this clone's unmount for root,
//!  read only through descriptors root opened itself under the account's owner and mode rules.
//! Why:
//!  After a reboot the slot's identity record and the done receipt are gone,
//!  and a plan a removal wrote before it was killed still proves the clone was unmounted;
//!  root believes that plan only when its format,
//!  its dataset name,
//!  GUID and slot and the account's owner and mode terms all match,
//!  so a file of another account,
//!  a link or a plan of another clone never answers an unmount as done.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const done = aPlanAnswersDoneWhenMountedNowhere(checkout, owner, verified, slot, mountedNowhere);
//! ```

/// The private modes a plan folder and its record file carry.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::{
    PRIVATE_DIRECTORY_MODE,
    PRIVATE_FILE_MODE,
};
/// The wrapper folder name a plan sits below in the common Git directory.
use crate::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::DATA_FOLDER;
/// The folder name the destruction plans are filed under.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::CLONE_DESTRUCTION_PLANS_FOLDER;
/// The descriptor walk that refuses every link and mount boundary.
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at,
    open_file_at,
    open_root,
};
/// The plan grammar's reader over an open descriptor.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_the_plan_from_an_open_file;
/// The root handler's verified clone.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_clone_check::VerifiedClone;
/// `OsStr` is a borrowed operating-system name of raw bytes.
use std::ffi::OsStr;
/// The owner and mode bits a descriptor's metadata reports.
use std::os::unix::fs::MetadataExt;
/// `Path` is a borrowed filesystem path.
use std::path::Path;

/// What:
///  Whether an open directory belongs to the account root expects and is a directory.
/// Why:
///  Root reads the account's plan only through its own descriptors,
///  and the account the checkout belongs to must own each folder on the way to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const owned = (file, owner) => fstat(file).isDirectory() && fstat(file).uid === owner;
/// ```
fn an_owned_directory(
    held: &std::fs::File,
    account_owner: u32,
) -> bool {
    return match held.metadata() {
        Ok(facts) => facts.is_dir() && facts.uid() == account_owner,
        Err(_error) => false,
    };
}

/// What:
///  Whether an open plan folder is the account's private folder.
/// Why:
///  The account-side reader refuses a folder another owner has or a mode other than `0700`,
///  and root applies the same terms to the folder it opened itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const privateFolder = (file, owner) => an_owned_directory(file, owner) && (fstat(file).mode & 0o7777) === PRIVATE_DIRECTORY_MODE;
/// ```
fn an_owned_private_plan_folder(
    held: &std::fs::File,
    account_owner: u32,
) -> bool {
    return match held.metadata() {
        Ok(facts) => {
            facts.is_dir()
                && facts.uid() == account_owner
                && facts.mode() & 0o7777 == PRIVATE_DIRECTORY_MODE
        }
        Err(_error) => false,
    };
}

/// What:
///  Whether an open plan record is the account's private regular file.
/// Why:
///  A record another account owns,
///  a link,
///  a directory or a mode wider than `0600` is no plan root believes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const privateFile = (file, owner) => fstat(file).isFile() && fstat(file).uid === owner && (fstat(file).mode & 0o7777) === PRIVATE_FILE_MODE;
/// ```
fn an_owned_private_plan_record(
    held: &std::fs::File,
    account_owner: u32,
) -> bool {
    return match held.metadata() {
        Ok(facts) => {
            facts.is_file()
                && facts.uid() == account_owner
                && facts.mode() & 0o7777 == PRIVATE_FILE_MODE
        }
        Err(_error) => false,
    };
}

/// What:
///  Whether the account's own plan on disk names this clone's dataset,
///  GUID and slot,
///  read only through descriptors root opened itself with no link and no mount boundary followed.
/// Why:
///  After a reboot the slot's record and the done receipt are gone,
///  and a plan a removal wrote before it was killed still proves the clone was already unmounted;
///  root believes that plan only under the account's owner and mode rules,
///  its own grammar and the clone's dataset name,
///  GUID and slot,
///  so a file of another account,
///  a link or a plan for another clone never answers an unmount as done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proves = (checkout, owner, verified, slot) => readPlanUnderRootRules(checkout, owner, verified.dataset)?.matches(verified.datasetName, slot);
/// ```
pub(super) fn a_plan_proves_this_clone_for_root(
    checkout: &Path,
    account_owner: u32,
    verified: &VerifiedClone,
    canonical_slot: &Path,
) -> bool {
    let checkout_root: std::fs::File = match open_root(checkout) {
        Ok(held) => held,
        Err(_error) => return false,
    };
    let common: std::fs::File = match open_directory_at(&checkout_root, OsStr::new(".git")) {
        Ok(held) => held,
        Err(_error) => return false,
    };
    if !an_owned_directory(&common, account_owner) {
        return false;
    }
    let wrapper: std::fs::File = match open_directory_at(&common, OsStr::new(DATA_FOLDER.current)) {
        Ok(held) => held,
        Err(_error) => return false,
    };
    if !an_owned_directory(&wrapper, account_owner) {
        return false;
    }
    let plans: std::fs::File =
        match open_directory_at(&wrapper, OsStr::new(CLONE_DESTRUCTION_PLANS_FOLDER)) {
            Ok(held) => held,
            Err(_error) => return false,
        };
    if !an_owned_private_plan_folder(&plans, account_owner) {
        return false;
    }
    let name: String = verified.dataset.file_name();
    let record: std::fs::File = match open_file_at(&plans, OsStr::new(name.as_str())) {
        Ok(held) => held,
        Err(_error) => return false,
    };
    if !an_owned_private_plan_record(&record, account_owner) {
        return false;
    }
    let plan = match read_the_plan_from_an_open_file(record, Some(name.as_str())) {
        Ok(found) => found,
        Err(_refusal) => return false,
    };
    return plan.facts.clone_guid == verified.dataset
        && plan.facts.clone_dataset == verified.dataset_name
        && plan.facts.target == canonical_slot;
}

/// What:
///  Whether a plan of this clone answers its unmount as done while the clone is mounted nowhere.
/// Why:
///  A plan never authorizes an unmount a slot record would have refused;
///  it only lets root answer that the clone's unmount already happened when the host table proves it is mounted nowhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = (checkout, owner, verified, slot, mountedNowhere) => mountedNowhere && aPlanProvesThisCloneForRoot(checkout, owner, verified, slot);
/// ```
pub(super) fn a_plan_answers_done_when_mounted_nowhere(
    checkout: &Path,
    account_owner: u32,
    verified: &VerifiedClone,
    canonical_slot: &Path,
    mounted_nowhere: bool,
) -> bool {
    return mounted_nowhere
        && a_plan_proves_this_clone_for_root(checkout, account_owner, verified, canonical_slot);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "a_plan_that_proves_an_unmounted_clone_tests.rs"]
mod tests;
