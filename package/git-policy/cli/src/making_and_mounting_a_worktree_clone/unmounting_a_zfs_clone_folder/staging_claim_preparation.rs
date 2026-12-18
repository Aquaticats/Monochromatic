//! Put the repository's claim in place before the handler can see the folder.
//!
//! The repository's removal claim already excludes another writer for the slot.
//! A stale-claim reader can still meet a retry,
//! so both hold only the individual claim they inspected.
//! The private copy queue never scans this sibling of `v1`.
//! See `doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//! "The staging claim".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! prepareClaim({ common, cache, guid, nonce }); // before publishing the unmount intent
//! ```

use super::staged_folder_identity::StagedFolderIdentity;
use super::staged_folder_record::read_record_text;
use super::staged_folder_record_text::record_from_text;
use super::staging_claim::{
    CLAIM_FOLDER,
    StagingClaim,
    staging_claim_path,
};
use super::staging_claim_file::{
    hold_claim,
    live_owner_words,
    owner_has_ended,
    read_claim,
    write_claim,
};
use super::staging_cleanup::clear_inherited_group_bit;
use super::staging_folder_name::{staging_folder_name, staging_record_name};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at, make_directory_at, rename_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at, open_root,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::current_copy_owner;
use std::ffi::OsStr;
use std::fs::File;
use std::io::{Error, ErrorKind};
use std::os::unix::fs::MetadataExt;
use std::path::{Path,PathBuf};

/// The accepted cache design makes both new directories private to this account.
const PRIVATE: u32 = 0o700;

/// Descend from the common directory one component at a time.
/// No recovery reader may create a missing queue just to inspect it.
pub(crate) fn open_claims(
    common: &Path,
    create: bool,
) -> std::io::Result<File> {
    let mut parent = open_root(common)?;
    // What: the account that owns the checkout's common Git directory is the owner the claim folders must have.
    // Why:  the handler runs as root while the removal that wrote the claim runs as the checkout's account,
    //       so comparing with the reader's own effective user refused every real removal at `removal-request` (issue 7036).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const accountOwner = fs.statSync(common).uid;
    // ```
    let account_owner: u32 = parent.metadata()?.uid();
    for name in Path::new(CLAIM_FOLDER) {
        if create && make_directory_at(&parent, name, PRIVATE)? {
            parent.sync_all()?;
        }
        let held = open_directory_at(&parent, name)?;
        let facts = held.metadata()?;
        if facts.uid() != account_owner || facts.mode() & 0o777 != PRIVATE {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                format!(
                    "the staging claim path component {name:?} must belong to the checkout's owner with mode {PRIVATE:04o}"
                ),
            ));
        }
        parent = held;
    }
    return Ok(parent);
}

/// The cache pin must already have been verified against this same open directory.
/// Use the canonical GUID for every final name.
/// A standing unclaimed folder is legacy evidence,
/// never proof that this removal created it.
pub(crate) fn prepare_claim(
    common: &Path,
    cache: &File,
    guid: DatasetGuid,
    nonce: &str,
    attempt: &StagingClaimAttempt,
) -> Result<(), String> {
    if attempt.common_dir.as_path() != common || attempt.guid != guid {
        return Err(String::from(
            "the removal attempt names another repository or clone than the staging claim it would make",
        ));
    }
    let claims = match open_claims(common, true) {
        Ok(claims) => claims,
        Err(error) => {
            return Err(format!(
                "could not open {} for the staging claim: {error}",
                common.join(CLAIM_FOLDER).display()
            ));
        }
    };
    let name = staging_folder_name(guid);
    let pending = format!(".{name}.preparing");
    let owner = attempt.owner.as_str();
    let attempt_id = attempt.attempt.as_str();
    let held = hold_claim(&claims, guid)?;
    let previous = match read_claim(&claims, guid) {
        Ok(previous) => previous,
        Err(refusal) => return Err(refusal.message()),
    };
    if held.is_some() != previous.is_some() {
        return Err(format!(
            "the claim for {name} changed before the unmount request"
        ));
    }
    // What: `same_attempt` is true only for this attempt's own retry of the request.
    // Why:  one process runs many attempts, and another attempt of the same process must not take a claim while this attempt works.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sameAttempt = previous?.owner === owner && previous?.attempt === attemptId;
    // ```
    let same_attempt = match previous.as_ref() {
        Some(claim) => claim.owner == owner && claim.attempt.as_deref() == Some(attempt_id),
        None => false,
    };
    if let Some(claim) = &previous
        && !same_attempt
        && !owner_has_ended(claim, &staging_claim_path(common, guid))?
    {
        let claim_path = staging_claim_path(common, guid);
        return Err(format!(
            "another removal still owns the staging folder {name}: {}. Nothing was unmounted or destroyed. Ways forward: wait for that process to finish and run the removal again; if it is this checkout's background commit service, end it with `git monochromatic-git-policy-cli service stop` in the worktree whose service it is first. A claim whose attempt has ended is taken over by the next command",
            live_owner_words(claim, claim_path.as_path())
        ));
    }
    match open_directory_at(cache, OsStr::new(&name)) {
        Ok(folder) => {
            let Some(mut claim) = previous else {
                return Ok(());
            };
            check_identity(&folder, &claim.identity, &name)?;
            claim.nonce = String::from(nonce);
            claim.owner = String::from(owner);
            claim.attempt = Some(String::from(attempt_id));
            claim.attempt_ended = false;
            return match write_claim(&claims, &claim) {
                Ok(()) => Ok(()),
                Err(refusal) => Err(refusal.message()),
            };
        }
        Err(error) if error.raw_os_error() == Some(libc::EXDEV) => {
            // Only the root handler can recover the original from its file handle.
            // Never take the mounted clone's visible inode for the folder beneath it.
            let Some(mut claim) = previous else {
                return Ok(());
            };
            let text = match read_record_text(cache, guid) {
                Ok(text) => text,
                Err(refusal) => return Err(refusal.message()),
            };
            let Some(text) = text else {
                return Err(format!(
                    "a mount covers {name} and no staged record describes it"
                ));
            };
            let record = match record_from_text(&text, guid) {
                Ok(record) => record,
                Err(refusal) => return Err(refusal.message()),
            };
            if record.identity != claim.identity {
                return Err(format!(
                    "the staged record and claim for {name} identify different folders"
                ));
            }
            claim.nonce = String::from(nonce);
            claim.owner = String::from(owner);
            claim.attempt = Some(String::from(attempt_id));
            claim.attempt_ended = false;
            return match write_claim(&claims, &claim) {
                Ok(()) => Ok(()),
                Err(refusal) => Err(refusal.message()),
            };
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "could not inspect the staging folder {name}: {error}"
            ));
        }
    }
    let folder = if let Some(claim) = &previous {
        // A killed writer may have saved the claim before publishing the name.
        let folder = match open_directory_at(cache, OsStr::new(&pending)) {
            Ok(folder) => folder,
            Err(error) => {
                return Err(format!(
                    "the staging folder {name} is absent and its preparation cannot be verified: {error}"
                ));
            }
        };
        check_identity(&folder, &claim.identity, &pending)?;
        folder
    } else {
        let record = staging_record_name(guid);
        match entry_metadata_at(cache, OsStr::new(&record)) {
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(format!("could not inspect {record}: {error}")),
            Ok(_) => {
                return Err(format!(
                    "the unclaimed staging record {record} has no folder. Inspect it with the Git wrapper's doctor before retrying"
                ));
            }
        }
        let made = match make_directory_at(cache, OsStr::new(&pending), PRIVATE) {
            Ok(made) => made,
            Err(error) => return Err(format!("could not prepare {name}: {error}")),
        };
        if !made {
            return Err(format!(
                "an unclaimed entry {pending} already exists. Leave it in place and inspect the interrupted removal"
            ));
        }
        if let Err(error) = clear_inherited_group_bit(cache, OsStr::new(&pending), PRIVATE) {
            return Err(format!(
                "could not prepare {pending} for the handler: {error}"
            ));
        }
        match open_directory_at(cache, OsStr::new(&pending)) {
            Ok(folder) => folder,
            Err(error) => return Err(error.to_string()),
        }
    };
    let identity = match StagedFolderIdentity::of(&folder) {
        Ok(identity) => identity,
        Err(refusal) => return Err(refusal.message()),
    };
    if identity.mode != PRIVATE || identity.owner != rustix::process::geteuid().as_raw() {
        return Err(format!(
            "the prepared staging folder {pending} must belong to this account with mode {PRIVATE:04o}"
        ));
    }
    let claim = StagingClaim {
        guid,
        nonce: String::from(nonce),
        owner: String::from(owner),
        attempt: Some(String::from(attempt_id)),
        attempt_ended: false,
        identity,
    };
    if let Err(refusal) = write_claim(&claims, &claim) {
        return Err(refusal.message());
    }
    if let Err(error) = rename_at(cache, OsStr::new(&pending), cache, OsStr::new(&name), false) {
        return Err(format!(
            "could not publish {name} without replacing another entry: {error}"
        ));
    }
    if let Err(error) = cache.sync_all() {
        return Err(format!(
            "could not sync the staging folder name {name}: {error}"
        ));
    }
    let published = match open_directory_at(cache, OsStr::new(&name)) {
        Ok(published) => published,
        Err(error) => return Err(error.to_string()),
    };
    return check_identity(&published, &claim.identity, &name);
}

/// What:
///  Give this process's claim back when its removal attempt ends.
/// Why:
///  A long-lived commit service makes the claim of an attempt that stopped without removing the clone,
///  and a claim naming that live service blocks every later removal.
///  Rewriting the claim as ended is one atomic rename:
///  a kill before it leaves the claim naming a process that is gone,
///  which today's rule already lets the next command take,
///  and a kill after it leaves an ended claim the next command takes.
///  Only the attempt that owns the claim gives it back;
///  another attempt's claim,
///  or one already ended or gone,
///  is left alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// releaseAttemptClaim(common, guid); // best effort; the process's death still frees an active claim
/// ```
pub(crate) fn release_attempt_claim(
    common: &Path,
    guid: DatasetGuid,
    owner: &str,
    attempt: &str,
) -> Result<(), String> {
    // What: `open_claims(common, false)` opens the claim folder without creating a missing one.
    // Why:  an attempt that never reached its claim has no folder to touch, and no recovery reader creates one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claims = openClaims(common, false); // NotFound means there is no claim to give back
    // ```
    let claims = match open_claims(common, false) {
        Ok(claims) => claims,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(format!(
                "could not open {} to give the staging claim back: {error}",
                common.join(CLAIM_FOLDER).display()
            ));
        }
    };
    // What: the claim is read without taking another command's short reservation.
    // Why:  no other attempt may take an active claim over until this write marks it ended,
    //       and a reservation that another reader held would make the attempt end without giving its claim back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const claim = readClaim(claims, guid);
    // if (!claim) return;
    // ```
    let Some(mut claim) = (match read_claim(&claims, guid) {
        Ok(claim) => claim,
        Err(refusal) => return Err(refusal.message()),
    }) else {
        return Ok(());
    };
    // What: the claim's owner and attempt are compared with this attempt before rewriting it.
    // Why:  another attempt that has already taken the claim over must not be marked ended by this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (claim.owner !== owner || claim.attempt !== attempt || claim.attemptEnded) return;
    // claim.attemptEnded = true;
    // writeClaim(claims, claim);
    // ```
    if claim.owner != owner || claim.attempt.as_deref() != Some(attempt) || claim.attempt_ended {
        return Ok(());
    }
    claim.attempt_ended = true;
    return match write_claim(&claims, &claim) {
        Ok(()) => Ok(()),
        Err(refusal) => Err(refusal.message()),
    };
}

/// What:
///  One removal attempt's identity and the claim it gives back when it ends.
/// Why:
///  The claim names the attempt that made it by a token of its own,
///  not only the process,
///  so another attempt of the same long-lived service is refused while this one is live;
///  and when this attempt ends by any path its drop marks the claim ended,
///  while a killed process leaves a claim today's dead-owner check already frees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StagingClaimAttempt { constructor(commonDir, guid) { this.owner = currentCopyOwner().token(); this.attempt = freshNonce(); } [Symbol.dispose]() { releaseAttemptClaim(...); } }
/// ```
pub(crate) struct StagingClaimAttempt {
    /// The repository whose staging claim this attempt makes.
    common_dir: PathBuf,
    /// The clone whose staging claim this attempt makes.
    guid: DatasetGuid,
    /// The process owner token the claim names.
    owner: String,
    /// The attempt's own token,
    /// which distinguishes it from another attempt of the same process.
    attempt: String,
}

impl StagingClaimAttempt {
    /// What:
    ///  Begin one removal attempt for a clone's staging claim.
    /// Why:
    ///  Its tokens are made once before the claim is written and live as long as the attempt's value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const value = StagingClaimAttempt.begin(commonDir, guid);
    /// ```
    pub(crate) fn begin(
        common_dir: &Path,
        guid: DatasetGuid,
    ) -> Result<StagingClaimAttempt, String> {
        // What: `current_copy_owner` names this process by pid, birth identity and namespace.
        // Why:  a killed process leaves a claim whose owner no longer matches this identity.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const owner = currentCopyOwner().token();
        // ```
        let owner = match current_copy_owner() {
            Ok(current) => current.token(),
            Err(error) => return Err(error.0),
        };
        // What: `RequestNonce::fresh` draws 32 random lowercase hex digits for the attempt token.
        // Why:  two attempts in one process need tokens no reader can confuse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const attempt = RequestNonce.fresh().asStr();
        // ```
        let attempt = match RequestNonce::fresh() {
            Ok(nonce) => nonce.as_str().to_owned(),
            Err(refusal) => return Err(refusal.message()),
        };
        return Ok(StagingClaimAttempt {
            common_dir: common_dir.to_path_buf(),
            guid,
            owner,
            attempt,
        });
    }
}

impl Drop for StagingClaimAttempt {
    /// Give this attempt's claim back when the attempt ends.
    fn drop(&mut self) {
        // What: the release result is logged because a drop cannot return it, and the process's death still frees the claim.
        // Why:  a failed release must not panic or hide why the claim stayed active.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { releaseAttemptClaim(this.commonDir, this.guid, this.owner, this.attempt); } catch (error) { warn(...); }
        // ```
        if let Err(said) = release_attempt_claim(
            self.common_dir.as_path(),
            self.guid,
            self.owner.as_str(),
            self.attempt.as_str(),
        ) {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(
                "stagingClaimAttempt",
                format!("the staging claim attempt could not be given back: {said}").as_str(),
            );
        }
    }
}

/// The identity includes birth time when available.
/// A device change is a refusal here even if the inode number happens to agree.
fn check_identity(
    folder: &File,
    expected: &StagedFolderIdentity,
    name: &str,
) -> Result<(), String> {
    let found = match StagedFolderIdentity::of(folder) {
        Ok(found) => found,
        Err(refusal) => return Err(refusal.message()),
    };
    if &found != expected {
        return Err(format!(
            "the folder {name} differs from its staging claim. Keep both and inspect the interrupted removal"
        ));
    }
    return Ok(());
}

#[cfg(test)]
#[path = "staging_claim_preparation_tests.rs"]
mod tests;
