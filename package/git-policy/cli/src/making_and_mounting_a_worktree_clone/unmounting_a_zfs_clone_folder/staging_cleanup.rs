//! What:
//!  The wrapper's cleanup of one staging folder:
//!  the claim read,
//!  the dead-owner test,
//!  the folder's identity compare,
//!  the mount and entry refusals,
//!  one `rmdir`,
//!  the record's unlink and the claim's release.
//! Why:
//!  The accepted design makes the cleanup `rmdir`-only and never recursive,
//!  stops at any mount,
//!  and removes a name only where its own claim and that claim's recorded identity agree with it
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "What the wrapper removes and when";
//!  `doc/decision/cli-git-zfs-staging-under-cache.md`,
//!  "Decision").
//!  A folder that holds anything or carries a mount is kept and reported,
//!  because during an interrupted removal a clone is mounted inside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = cleanUpStagingFolder(request); // { kind: 'removed' } | { kind: 'kept'; step; said }
//! ```

use super::staged_folder_identity::{
    StagedFolderField,
    StagedFolderIdentity,
};
use super::staging_claim::{
    ClaimRefusal,
    StagingClaim,
};
use super::mounts_that_keep_the_staging_folder::staging_mount_refusal;
use super::staging_claim_file::{read_claim,hold_claim,owner_has_ended};
use super::staging_release_proof::{SavedAnswer,verify_release};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner;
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
use std::path::{
    Path,
    PathBuf,
};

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
    /// Only the command that just asked for this unmount can settle
    /// its own claim.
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
fn kept(
    step: &str,
    said: String,
) -> CleanupOutcome {
    return CleanupOutcome::Kept {
        step: String::from(step),
        said,
    };
}

/// One claim refusal as a kept outcome.
fn claim_kept(refusal: ClaimRefusal) -> CleanupOutcome {
    return kept("claim", refusal.message());
}

/// One identity mismatch in words.
fn moved(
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

/// What:
///  Clean one staging folder up.
/// Why:
///  Every proof runs before the one `rmdir`,
///  and the record and the claim are unlinked only after it,
///  so a refused folder keeps all three names for `doctor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = cleanUpStagingFolder(request);
/// ```
pub fn clean_up_staging_folder(request: &CleanupRequest<'_>) -> CleanupOutcome {
    return settle_after_request(request, None);
}

/// A reversal can replace the answer with a mount receipt.
/// Use the
/// unmount answer captured while it was still available.
pub(crate) fn settle_after_request(
    request: &CleanupRequest<'_>,
    previous: Option<&SavedAnswer>,
) -> CleanupOutcome {
    return clean_after_evidence(request, |claim| {
        return verify_release(request.cache, claim, previous);
    });
}

/// Keep the reservation on this claim while proving ownership,
/// checking
/// the record and removing the empty folder.
/// A competing retry will keep
/// its standing request instead of swapping our evidence underneath us.
fn clean_after_evidence(
    request: &CleanupRequest<'_>,
    prove: impl Fn(&StagingClaim) -> Result<(), String>,
) -> CleanupOutcome {
    let _reservation = match hold_claim(request.claim_directory, request.guid) {
        Ok(Some(held)) => held,
        Ok(None) => {
            return kept(
                "claim",
                String::from(
                    "no staging claim stands for this clone. Keep the folder and inspect its origin with `git monochromatic-git-policy-cli doctor`",
                ),
            );
        }
        Err(reason) => return kept("claim", reason),
    };
    let claim: StagingClaim = match read_claim(request.claim_directory, request.guid) {
        Ok(Some(claim)) => claim,
        Ok(None) => {
            return kept(
                "claim",
                String::from(
                    "no staging claim stands for this clone, so nothing proves the wrapper made the folder and it is kept and reported",
                ),
            );
        }
        Err(refusal) => return claim_kept(refusal),
    };
    match owner_has_ended(&claim, request.claim_path) {
        Ok(true) => {}
        Ok(false)
            if request.finish_own_request
                && current_copy_owner().is_ok_and(|owner| return owner.token() == claim.owner) => {}
        Ok(false) => {
            return kept(
                "owner",
                String::from(
                    "another command still owns the staging claim. Leave its folder in place until it finishes",
                ),
            );
        }
        Err(reason) => return kept("owner", reason),
    }
    let name: String = staging_folder_name(request.guid);
    let folder: std::fs::File = match open_directory_at(
        request.cache,
        OsString::from(name.as_str()).as_os_str(),
    ) {
        Ok(folder) => folder,
        Err(error) if error.raw_os_error() == Some(libc::ENOENT) => {
            return release_the_claim(request, &claim, name.as_str());
        }
        Err(error) if error.raw_os_error() == Some(libc::EXDEV) => {
            return kept(
                "mount",
                format!(
                    "a mount covers the folder {name} in the host namespace, so it is kept and reported"
                ),
            );
        }
        Err(error) => {
            return kept(
                "folder",
                format!("the folder {name} could not be held without crossing a mount: {error}"),
            );
        }
    };
    let found: StagedFolderIdentity = match StagedFolderIdentity::of(&folder) {
        Ok(found) => found,
        Err(refusal) => return kept("identity", refusal.message()),
    };
    let fields: Vec<StagedFolderField> = found.differences(&claim.identity);
    if !fields.is_empty() {
        return kept(
            "identity",
            moved(fields.as_slice(), &claim.identity, &found),
        );
    }
    if let Err(reason) = prove(&claim) {
        return kept("record", reason);
    }
    let path: PathBuf = request.cache_path.join(name.as_str());
    if let Some((step, reason)) = staging_mount_refusal((request.mounts)(), path.as_path()) {
        return kept(step, reason);
    }
    match crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::entry_names(&folder) {
        Ok(names) if names.is_empty() => {}
        Ok(names) => {
            return kept(
                "holds-entries",
                format!(
                    "the folder {name} holds {} entries, so it is kept and reported rather than deleted with them",
                    names.len()
                ),
            );
        }
        Err(error) => {
            return kept(
                "holds-entries",
                format!("the folder {name} could not be listed: {error}"),
            );
        }
    }
    // The descriptor still describes the original after a rename. Keep it open
    // until rmdir so a removed inode cannot be reused for another directory.
    if let Err(reason) = prove(&claim) {
        return kept("record", reason);
    }
    // The handler writes as root. An unproved temporary entry must not
    // lose the claim or the published record needed to interpret it.
    let check_pending = || {
        return super::staged_folder_record::matching_temporary(
            request.cache,
            request.guid,
            libc::uid_t::MIN,
        );
    };
    let pending = match check_pending() {
        Ok(stands) => stands,
        Err(said) => return kept("temporary-record", said),
    };
    if let Some(refusal) = recheck_the_staging_names(request, &claim, name.as_str()) {
        return refusal;
    }
    if let Err(error) = remove_at(
        request.cache,
        OsString::from(name.as_str()).as_os_str(),
        true,
    ) {
        return kept(
            "rmdir",
            format!(
                "`rmdir` of {name} refused: {error}. The folder and its record are kept and reported."
            ),
        );
    }
    if pending {
        // Reopen after rmdir. A replacement is not the file we checked.
        match check_pending() {
            Ok(false) => {}
            Err(said) => {
                return kept(
                    "temporary-record",
                    format!("The empty folder {name} was removed. {said}"),
                );
            }
            Ok(true) => {
                let temp = staging_temporary_name(request.guid);
                if let Err(error) = remove_at(request.cache, std::ffi::OsStr::new(&temp), false) {
                    return kept(
                        "temporary-record",
                        format!(
                            "The empty folder {name} was removed but {temp} could not be unlinked ({error}). Keep the claim and check cache permissions"
                        ),
                    );
                }
            }
        }
    }
    let record_name = OsString::from(staging_record_name(request.guid));
    if let Err(error) = remove_at(request.cache, record_name.as_os_str(), false) {
        return kept(
            "record",
            format!(
                "the empty folder {name} was removed but its staging record could not be unlinked ({error}). Keep the claim and check the cache permissions"
            ),
        );
    }
    let claim_name = OsString::from(staging_claim_name(request.guid));
    if let Err(error) = remove_at(request.claim_directory, claim_name.as_os_str(), false) {
        return kept(
            "claim",
            format!(
                "the folder {name} and its record were removed but the claim could not be released ({error}). Check the claim directory's permissions before the next removal"
            ),
        );
    }
    return CleanupOutcome::Removed {
        record: true,
        claim: true,
    };
}

/// The mount scan and directory listing can both outlive a change to the names.
/// Check the current claim and reopen the child without crossing a mount.
/// The final kernel rmdir still rejects a mount or a new entry.
fn recheck_the_staging_names(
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
    if current != expected.identity {
        let changed = current.differences(&expected.identity);
        return Some(kept(
            "identity",
            moved(&changed, &expected.identity, &current),
        ));
    }
    return None;
}

/// Release a claim whose folder was never made.
fn release_the_claim(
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
    let cache: std::fs::File =
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::open_cache(home)
            .map_err(|refusal| return refusal.message())?;
    crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::check_live_pin(&cache, pin)
        .map_err(|refusal| return refusal.message())?;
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
    return crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_home_and_cache::open_cache(home)
        .map_err(|refusal| return refusal.message());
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
            clear_inherited_group_bit(cache, name.as_os_str(), wanted)
                .map_err(|error| return format!("the staging folder {name:?} could not be prepared for the handler's mode {wanted:04o}: {error}"))?;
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
