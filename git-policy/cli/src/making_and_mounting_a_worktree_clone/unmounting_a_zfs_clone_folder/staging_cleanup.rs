//! What:
//!  The staging cleanup request and outcome,
//!  the folder creation controls and the checks on a directory name.
//! Why:
//!  A missing name may still be in preparation.
//!  A live name must still identify the directory held across the mount scan.
//!  The removal calls these checks before unlinking anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const released = releaseTheClaim(request, claim, name);
//! ```

use super::staged_folder_identity::{
    StagedFolderField,
    StagedFolderIdentity,
};
use super::staging_claim::{
    ClaimRefusal,
    StagingClaim,
};
use super::staging_claim_file::read_claim;
use super::staging_folder_name::{
    staging_claim_name,
    staging_folder_name,
    staging_record_name,
    staging_temporary_name,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at;
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use std::ffi::OsString;
use std::path::Path;

/// What:
///  One folder's cleanup and every fact it is judged by.
/// Why:
///  The claim's folder,
/// the account's cache and the live mount table travel together,
///  so a removal cannot check one clone's claim against another folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CleanupRequest = { cache; cachePath; claimDirectory; guid; finishOwnRequest; mounts };
/// ```
pub struct CleanupRequest<'a> {
    /// The account's cache descriptor.
    pub cache: &'a std::fs::File,
    /// The account's cache folder.
    pub cache_path: &'a Path,
    /// The claim folder,
    /// held by a descriptor.
    pub claim_directory: &'a std::fs::File,
    /// The clone's GUID.
    pub guid: DatasetGuid,
    /// Only the command that just asked for this unmount can settle its own claim.
    /// A sweep of another command's work requires death.
    pub finish_own_request: bool,
    /// The whole table in this process's namespace or the reason it could not be established.
    pub mounts: &'a dyn Fn() -> std::io::Result<Vec<MountFacts>>,
    /// The claim's own path,
    /// which the dead-owner test names.
    pub claim_path: &'a Path,
}

/// What:
///  What the cleanup did.
/// Why:
///  A person needs to know which of the three names left,
///  and a kept folder names the step that kept it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CleanupOutcome = { kind: 'removed'; record: boolean; claim: boolean } | { kind: 'released-no-folder' } | { kind: 'kept'; step; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CleanupOutcome {
    /// The folder left by `rmdir`,
    /// and the record and claim with it.
    Removed {
        /// Whether the record was there and was unlinked.
        record: bool,
        /// Whether the claim was there and was released.
        claim: bool,
    },
    /// The claim named a folder that was never made,
    /// which the sweep releases with a notice.
    ReleasedNoFolder,
    /// Evidence remains.
    /// The step names any partial cleanup and what to inspect.
    Kept {
        /// The step that kept it.
        step: String,
        /// What refused.
        said: String,
    },
}

impl CleanupOutcome {
    /// The word a report carries.
    pub fn word(&self) -> &'static str {
        return match self {
            CleanupOutcome::Removed {
                ..
            } => "removed",
            CleanupOutcome::ReleasedNoFolder => "released-no-folder",
            CleanupOutcome::Kept {
                ..
            } => "kept",
        };
    }
}

/// One refusal as a kept outcome.
pub(super) fn kept(
    step: &str,
    said: String,
) -> CleanupOutcome {
    return CleanupOutcome::Kept {
        step: String::from(step),
        said,
    };
}

/// One claim refusal as a kept outcome.
pub(super) fn claim_kept(refusal: ClaimRefusal) -> CleanupOutcome {
    return kept("claim", refusal.message());
}

/// One identity mismatch in words.
pub(super) fn moved(
    fields: &[StagedFolderField],
    recorded: &StagedFolderIdentity,
    found: &StagedFolderIdentity,
) -> String {
    return format!(
        "the folder differs from the claim's identity in the {}; the claim says {} and the folder reads {}",
        StagedFolderIdentity::field_names(fields),
        recorded.describe(),
        found.describe()
    );
}

/// The mount scan and directory listing can both outlive a change to the names.
/// Check the current claim and reopen the child without crossing a mount.
/// The final kernel rmdir still rejects a mount or a new entry.
pub(super) fn recheck_the_staging_names(
    request: &CleanupRequest<'_>,
    expected: &StagingClaim,
    name: &str,
) -> Option<CleanupOutcome> {
    match read_claim(request.claim_directory, request.guid) {
        Ok(Some(current)) if &current == expected => {}
        Err(refusal) => return Some(claim_kept(refusal)),
        Ok(_) => {
            return Some(kept(
                "claim",
                format!(
                    "the staging claim for {name} changed during the mount check. The folder and record were kept"
                ),
            ));
        }
    }
    let held = match open_directory_at(request.cache, std::ffi::OsStr::new(name)) {
        Ok(current) => current,
        Err(error) => {
            return Some(kept(
                "folder",
                format!("the staging folder {name} could not be reopened safely ({error})"),
            ));
        }
    };
    let current = match StagedFolderIdentity::of(&held) {
        Ok(identity) => identity,
        Err(refusal) => return Some(kept("identity", refusal.message())),
    };
    let changed: Vec<StagedFolderField> = current.differences(&expected.identity);
    if !changed.is_empty() {
        return Some(kept(
            "identity",
            moved(&changed, &expected.identity, &current),
        ));
    }
    return None;
}

/// Release a claim whose folder was never made.
pub(super) fn release_the_claim(
    request: &CleanupRequest<'_>,
    claim: &StagingClaim,
    name: &str,
) -> CleanupOutcome {
    use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::entry_metadata_at;
    for (step, remaining) in [
        ("preparing", format!(".{name}.preparing")),
        ("record", staging_record_name(request.guid)),
        ("record", staging_temporary_name(request.guid)),
        ("folder", String::from(name)),
    ] {
        match entry_metadata_at(request.cache, std::ffi::OsStr::new(&remaining)) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return kept(
                    step,
                    format!(
                        "could not inspect {remaining} after the folder was absent ({error}). Keep the claim and check access to the cache"
                    ),
                );
            }
            Ok(_) => {
                return kept(
                    step,
                    format!(
                        "{remaining} still stands after the staging folder was absent. Keep the claim and inspect this removal with `git monochromatic-git-policy-cli doctor`"
                    ),
                );
            }
        }
    }
    match read_claim(request.claim_directory, request.guid) {
        Ok(Some(current)) if &current == claim => {}
        Err(refusal) => return claim_kept(refusal),
        Ok(_) => {
            return kept(
                "claim",
                format!(
                    "the claim for {name} changed during the absence check. Leave it for the next removal"
                ),
            );
        }
    }
    let claim_name: OsString = OsString::from(staging_claim_name(request.guid));
    return match remove_at(request.claim_directory, claim_name.as_os_str(), false) {
        Ok(()) => CleanupOutcome::ReleasedNoFolder,
        Err(error) => kept(
            "claim",
            format!("the claim's folder is absent and its claim could not be released: {error}"),
        ),
    };
}

/// What:
///  Drop only the extra setgid bit on an empty staging folder owned by this account.
/// Why:
///  Linux inherits the cache's group bit even with an owner-only mkdir mode.
///  The handler records exactly 0700.
///  Work through the held directory with no link or mount crossing.
///  A previous build left empty folders at 2700.
///  Retrying the removal must work without changing a populated directory or granting missing permissions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (owned && empty && mode === (wanted | setgid)) await held.chmod(wanted);
/// ```
pub(super) fn clear_inherited_group_bit(
    cache: &std::fs::File,
    name: &std::ffi::OsStr,
    wanted: u32,
) -> std::io::Result<()> {
    use std::os::unix::fs::{
        MetadataExt,
        PermissionsExt,
    };

    use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names;

    let held: std::fs::File = open_directory_at(cache, name)?;
    let facts: std::fs::Metadata = held.metadata()?;
    if facts.mode() & 0o7777 == (wanted | libc::S_ISGID)
        && facts.uid() == rustix::process::geteuid().as_raw()
        && entry_names(&held)?.is_empty()
    {
        held.set_permissions(std::fs::Permissions::from_mode(wanted))?;
    }
    return Ok(());
}

/// What:
///  Make the per-removal folder after the pin check,
///  which is the wrapper's creation step.
/// Why:
///  A bind made before the `user-cache` dataset mounts lands on the home
///  underlay and is hidden when the dataset mounts later,
///  so the pin is checked before the folder exists
///  (`doc/decision/cli-git-zfs-staging-under-cache.md`,
///  "Decision").
///  A folder that is already there is reported rather than replaced,
///  because only the claim proves the wrapper made it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = createTheStagingFolder(home, pin, guid);
/// ```
pub fn create_the_staging_folder(
    home: &Path,
    pin: &crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::UserCachePin,
    guid: DatasetGuid,
) -> Result<bool, String> {
    let cache: std::fs::File = match crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::open_cache(home) {
        Ok(cache) => cache,
        Err(refusal) => return Err(refusal.message()),
    };
    if let Err(refusal) = crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::check_live_pin(&cache, pin) {
        return Err(refusal.message());
    }
    return make_staging_folder(&cache, guid);
}

/// What:
///  The account's cache folder reached from its home,
///  which the cancel command's staged-state settle opens before it cleans a folder.
/// Why:
///  The accessor keeps the deliberate one-mount hop in this module beside the cleanup that reads the same descriptor.
///  Its caller is `removing_a_worktree_clone_and_settling_what_it_leaves/cancelling_a_zfs_clone_removal/the_staged_state.rs`
///  (plan step 17),
///  built on its own branch while `1f5aa01430` removed this function from `main` as uncalled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cache = theAccountCache(home);
/// ```
pub fn the_account_cache(home: &Path) -> Result<std::fs::File, String> {
    return match crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::open_cache(home) {
        Ok(cache) => Ok(cache),
        Err(refusal) => Err(refusal.message()),
    };
}

/// What:
///  Make the per-removal folder after the pin check.
/// Why:
///  The wrapper creates it,
///  and it refuses an entry it did not make rather than removing it.
///  A folder that stands already is the state the step owes,
///  which is what an interrupted removal of the same clone leaves,
///  and a clone that removal left mounted on the folder covers its name,
///  so the strict open the creation makes behind an `EEXIST` crosses nothing and refuses `EXDEV`.
///  That the name holds a directory is therefore asked on its own,
///  and the handler finishes the interrupted unmount from its own record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const made = makeStagingFolder(cache, guid);
/// ```
pub fn make_staging_folder(
    cache: &std::fs::File,
    guid: DatasetGuid,
) -> Result<bool, String> {
    let name: OsString = OsString::from(staging_folder_name(guid));
    let wanted: u32 = 0o700;
    let made: std::io::Result<bool> =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::make_directory_at(cache, name.as_os_str(), wanted);
    return match made {
        Ok(created) => {
            if let Err(error) = clear_inherited_group_bit(cache, name.as_os_str(), wanted) {
                return Err(format!("the staging folder {name:?} could not be prepared for the handler's mode {wanted:04o}: {error}"));
            }
            Ok(created)
        }
        Err(error) => {
            match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::a_directory_stands_at(
                cache,
                name.as_os_str(),
            ) {
                Ok(true) => Ok(false),
                Ok(false) | Err(_) => Err(format!(
                    "the staging folder {name:?} could not be made: {error}"
                )),
            }
        }
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "staging_cleanup_tests.rs"]
mod tests;
