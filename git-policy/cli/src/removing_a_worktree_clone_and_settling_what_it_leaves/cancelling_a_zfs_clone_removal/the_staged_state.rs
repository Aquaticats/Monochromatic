//! What:
//!  The staging folder a cancellation meets:
//!  whether one stands,
//!  its `rmdir`-only settlement on the answer,
//!  and the state in which it is kept and reported.
//! Why:
//!  The design settles the staging folder,
//!  its record and its claim on the answer that puts the clone back,
//!  by the accepted staging design's own rule
//!  (`doc/planning/cli-git-zfs-cancelled-or-interrupted-removal-and-cancel-command-design.md`,
//!  its "The act" and "Staging" sections).
//!  The removal's own cleanup is step 9's:
//!  a folder that holds anything or carries a mount is kept and reported,
//!  the claim must name this clone and an ended command or this removing command,
//!  and the folder's identity must match the claim's,
//!  so this module only decides whether there is any staging evidence.
//!  A reversal overwrites the unmount receipt with a mount receipt.
//!  Preserve the unmount answer while requesting the new mount and use it only after the
//!  returned mount and the original claim have both been verified.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const settled = staged.settle(guid); // { kind: 'no-staged-folder' } | { kind: 'removed' } | { kind: 'kept'; step; said }
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MOUNTINFO_PATH,
    MountFacts,
    read_staging_mounts,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim::{
    CLAIM_FOLDER,
    staging_claim_path,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_claim_preparation::open_claims;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_release_proof::{SavedAnswer,recorded_answer};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin::check_live_pin;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::user_cache_pin_record::{USER_CACHE_PIN_PATH,read_pin};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::removing_the_claimed_staging_folder::settle_after_request;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_cleanup::{
    CleanupOutcome,
    CleanupRequest,
    the_account_cache,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_folder_name::{
    staging_folder_name,
    staging_record_name,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What became of one clone's staged state.
/// Why:
///  The report names which of the three names left,
///  and a kept folder names the step that kept it,
///  so a person learns from the report whether a folder still holds a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Settlement = { kind: 'no-staged-folder' } | { kind: 'removed'; record; claim } | { kind: 'released-no-folder' } | { kind: 'kept'; step; said };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StagedSettlement {
    /// No staging folder,
    /// record or claim stood for this clone.
    NoStagedFolder,
    /// The folder left by `rmdir`,
    /// and its record and claim with it.
    Removed {
        /// Whether the record was there and was unlinked.
        record: bool,
        /// Whether the claim was there and was released.
        claim: bool,
    },
    /// The claim named a folder that was never made,
    /// and both left.
    ReleasedNoFolder,
    /// Everything was kept,
    /// and this is the step that kept it.
    Retained {
        /// The step that kept the folder.
        step: String,
        /// What refused.
        said: String,
    },
}

impl StagedSettlement {
    /// Whether every name was kept,
    /// which the command refuses on and the cancelling removal reports.
    pub fn is_retained(&self) -> bool {
        return matches!(self, StagedSettlement::Retained { .. });
    }
}

/// What:
///  The staged state,
///  as the command and the cancelling removal settle it.
/// Why:
///  A control answers this seam without a cache,
///  a claim folder or a mount table,
///  and the release answers it with step 9's own cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheStagedFolder { settle(guid: DatasetGuid): StagedSettlement }
/// ```
pub trait TheStagedFolder {
    /// Settle this clone's staged state on the answer that put the clone back.
    fn settle(
        &self,
        clone_guid: DatasetGuid,
    ) -> StagedSettlement;

    /// Read the old answer before a new mount can supersede it.
    /// A stand-in with no receipt store can leave the proof to its scripted settlement.
    fn before_reversal(
        &self,
        _guid: DatasetGuid,
    ) -> Option<SavedAnswer> {
        return None;
    }

    /// Only a verified replacement mount reaches this step.
    fn after_reversal(
        &self,
        guid: DatasetGuid,
        _previous: Option<&SavedAnswer>,
    ) -> StagedSettlement {
        return self.settle(guid);
    }
}

/// What:
///  The release answer:
///  the account's cache,
///  the repository's claim folder
///  and this process's mount table,
///  fed to step 9's `rmdir`-only cleanup.
/// Why:
///  The folder is the account's and the claim is the repository's,
///  and both are read through descriptors so no step resolves a path twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staged = new LiveTheStagedFolder(home, commonDir);
/// ```
pub struct LiveTheStagedFolder<'a> {
    /// The account's home.
    pub home: &'a Path,
    /// The repository's common Git directory.
    pub common_dir: &'a Path,
}

impl TheStagedFolder for LiveTheStagedFolder<'_> {
    fn settle(
        &self,
        clone_guid: DatasetGuid,
    ) -> StagedSettlement {
        return self.after_reversal(clone_guid, None);
    }

    fn before_reversal(
        &self,
        guid: DatasetGuid,
    ) -> Option<SavedAnswer> {
        return Some(recorded_answer(guid));
    }

    fn after_reversal(
        &self,
        clone_guid: DatasetGuid,
        previous: Option<&SavedAnswer>,
    ) -> StagedSettlement {
        let folder_name: String = staging_folder_name(clone_guid);
        let record_name: String = staging_record_name(clone_guid);
        let claim_path: PathBuf = staging_claim_path(self.common_dir, clone_guid);
        let cache_path: PathBuf = self.home.join(".cache");
        let mut stands: bool = false;
        for path in [
            cache_path.join(record_name).as_path(),
            cache_path.join(folder_name).as_path(),
            claim_path.as_path(),
        ] {
            match std::fs::symlink_metadata(path) {
                Ok(_) => stands = true,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return kept(
                        "staging-lookup",
                        format!(
                            "could not check {} ({error}). Its presence is unknown. Check access to the directory and retry the cancellation. Leave any staging files in place",
                            path.display()
                        ),
                    );
                }
            }
        }
        if !stands {
            return StagedSettlement::NoStagedFolder;
        }
        let cache: std::fs::File = match the_account_cache(self.home) {
            Ok(cache) => cache,
            Err(said) => return kept("cache", said),
        };
        let claim_folder: PathBuf = self.common_dir.join(CLAIM_FOLDER);
        let claim_directory: std::fs::File = match open_claims(self.common_dir, false) {
            Ok(folder) => folder,
            Err(error) => {
                return kept(
                    "claim-folder",
                    format!(
                        "the claim folder {} could not be held ({error})",
                        claim_folder.display()
                    ),
                );
            }
        };
        let pin = match read_pin(Path::new(USER_CACHE_PIN_PATH)) {
            Ok(pin) => pin,
            Err(error) => return kept("cache-pin", error.message()),
        };
        if let Err(error) = check_live_pin(&cache, &pin) {
            return kept("cache-pin", error.message());
        }
        let mounts: fn() -> std::io::Result<Vec<MountFacts>> = the_staging_mounts;
        let request: CleanupRequest<'_> = CleanupRequest {
            cache: &cache,
            cache_path: cache_path.as_path(),
            claim_directory: &claim_directory,
            guid: clone_guid,
            finish_own_request: true,
            mounts: &mounts,
            claim_path: claim_path.as_path(),
        };
        return of_the_cleanup(settle_after_request(&request, previous));
    }
}

/// The mount table this process reads for the staging settlement.
fn the_staging_mounts() -> std::io::Result<Vec<MountFacts>> {
    return read_staging_mounts(Path::new(MOUNTINFO_PATH));
}

/// One cleanup's outcome as the settlement the report reads.
fn of_the_cleanup(outcome: CleanupOutcome) -> StagedSettlement {
    return match outcome {
        CleanupOutcome::Removed {
            record,
            claim,
        } => StagedSettlement::Removed {
            record,
            claim,
        },
        CleanupOutcome::ReleasedNoFolder => StagedSettlement::ReleasedNoFolder,
        CleanupOutcome::Kept {
            step,
            said,
        } => StagedSettlement::Retained {
            step,
            said,
        },
    };
}

/// One kept folder.
fn kept(
    step: &str,
    said: String,
) -> StagedSettlement {
    return StagedSettlement::Retained {
        step: String::from(step),
        said,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_staged_state_tests.rs"]
mod tests;
