//! What:
//!  Reserve one staging claim and check the evidence before removing its files.
//! Why:
//!  A handler can still be binding a clone to the staged directory.
//!  Losing any of the checks would turn a name into permission to remove it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = cleanUpStagingFolder(request);
//! ```

use super::staging_cleanup::{CleanupOutcome,CleanupRequest,kept,claim_kept,moved,release_the_claim,recheck_the_staging_names};
use super::staging_claim::StagingClaim;
use super::staged_folder_identity::{StagedFolderField, StagedFolderIdentity};
use super::staging_folder_name::{staging_claim_name,staging_folder_name,staging_record_name,staging_temporary_name};
use super::mounts_that_keep_the_staging_folder::staging_mount_refusal;
use super::staging_claim_file::{read_claim,hold_claim,owner_has_ended,live_owner_words};
use super::staging_release_proof::{SavedAnswer,verify_release};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at;
use std::ffi::OsString;
use std::path::PathBuf;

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
/// Use the unmount answer captured while it was still available.
pub(crate) fn settle_after_request(
    request: &CleanupRequest<'_>,
    previous: Option<&SavedAnswer>,
) -> CleanupOutcome {
    return clean_after_evidence_with(
        request,
        ReleaseProof {
            cache: request.cache,
            previous,
        },
    );
}

/// What one cleanup asks of its evidence proof.
/// Why:
///  The release path proves the release from the cache and answer,
///  while the controls hand in their own proof.
trait EvidenceProof {
    /// Prove the release of one claim.
    fn prove(
        &mut self,
        claim: &StagingClaim,
    ) -> Result<(), String>;
}

/// The release proof over the held cache and saved answer.
struct ReleaseProof<'a> {
    cache: &'a std::fs::File,
    previous: Option<&'a SavedAnswer>,
}

impl EvidenceProof for ReleaseProof<'_> {
    fn prove(
        &mut self,
        claim: &StagingClaim,
    ) -> Result<(), String> {
        return verify_release(self.cache, claim, self.previous);
    }
}

/// The two caller closures as one proof.
#[cfg(test)]
struct ClosureProof<F>(F);

#[cfg(test)]
impl<F: Fn(&StagingClaim) -> Result<(), String>> EvidenceProof for ClosureProof<F> {
    fn prove(
        &mut self,
        claim: &StagingClaim,
    ) -> Result<(), String> {
        return (self.0)(claim);
    }
}

/// The control form of a cleanup's evidence proof.
#[cfg(test)]
pub(super) fn clean_after_evidence(
    request: &CleanupRequest<'_>,
    prove: impl Fn(&StagingClaim) -> Result<(), String>,
) -> CleanupOutcome {
    return clean_after_evidence_with(request, ClosureProof(prove));
}

/// The pending-temporary check the cleanup makes before and after its rmdir.
fn check_pending(request: &CleanupRequest<'_>) -> Result<bool, String> {
    return super::staged_folder_record::matching_temporary(
        request.cache,
        request.guid,
        libc::uid_t::MIN,
    );
}

/// Keep the reservation on this claim while proving ownership,
/// checking the record and removing the empty folder.
/// A competing retry will keep its standing request instead of swapping our evidence underneath us.
fn clean_after_evidence_with<P: EvidenceProof>(
    request: &CleanupRequest<'_>,
    mut prove: P,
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
        Ok(false) => {
            let finishes_own: bool = request.finish_own_request
                && match current_copy_owner() {
                    Ok(owner) => owner.token() == claim.owner,
                    Err(_error) => false,
                };
            if !finishes_own {
                // What: `live_owner_words` names the running process and the claim file in this refusal.
                // Why:  a person meeting another attempt's claim learns who owns it and how to wait for it or end the service holding it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return kept('owner', `another command still owns the staging claim: ${liveOwnerWords(claim, request.claim_path)} ...`);
                // ```
                return kept(
                    "owner",
                    format!(
                        "another command still owns the staging claim: {}. Leave its folder in place until it finishes, or end the background commit service of the worktree that started it with `git monochromatic-git-policy-cli service stop` if that process is the service, then run the removal again. A claim whose attempt has ended is taken over by the next command",
                        live_owner_words(&claim, request.claim_path)
                    ),
                );
            }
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
    if let Err(reason) = prove.prove(&claim) {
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
    if let Err(reason) = prove.prove(&claim) {
        return kept("record", reason);
    }
    // The handler writes as root. An unproved temporary entry must not
    // lose the claim or the published record needed to interpret it.
    let pending = match check_pending(request) {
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
        match check_pending(request) {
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
    // What: a record that is not there is no failure.
    // Why:  a handler that unmounts a clone at its slot writes none (issue 7227).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = await rm(recordName).then(() => true, (error) => { if (error.code === 'ENOENT') return false; throw error; });
    // ```
    let record: bool = match remove_at(request.cache, record_name.as_os_str(), false) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
        Err(error) => {
            return kept(
                "record",
                format!(
                    "the empty folder {name} was removed but its staging record could not be unlinked ({error}). Keep the claim and check the cache permissions"
                ),
            );
        }
    };
    let claim_name = OsString::from(staging_claim_name(request.guid));
    if let Err(error) = remove_at(request.claim_directory, claim_name.as_os_str(), false) {
        return kept(
            "claim",
            format!(
                "the folder {name} and any record of it were removed but the claim could not be released ({error}). Check the claim directory's permissions before the next removal"
            ),
        );
    }
    return CleanupOutcome::Removed {
        record,
        claim: true,
    };
}
