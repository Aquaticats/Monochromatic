//! Put the repository's claim in place before the handler can see the folder.
//!
//! The repository's removal claim already excludes another writer for the slot.
//! A stale-claim reader can still meet a retry, so both hold only the individual
//! claim they inspected. The private copy queue never scans this sibling of `v1`.
//! See `doc/planning/cli-git-zfs-staging-under-cache-design.md`, "The staging claim".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! prepareClaim({ common, cache, guid, nonce }); // before publishing the unmount intent
//! ```

use super::staged_folder_identity::StagedFolderIdentity;
use super::staged_folder_record::read_record_text;
use super::staged_folder_record_text::record_from_text;
use super::staging_claim::{CLAIM_FOLDER, StagingClaim, staging_claim_path};
use super::staging_claim_file::{read_claim, write_claim};
use super::staging_cleanup::clear_inherited_group_bit;
use super::staging_folder_name::{staging_claim_name, staging_folder_name, staging_record_name};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at, make_directory_at, rename_at,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_directory_at, open_file_at, open_root,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::{
    CopyOwner, current_copy_owner, token_owner_is_dead,
};
use std::ffi::OsStr;
use std::fs::File;
use std::io::{Error, ErrorKind};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// The accepted cache design makes both new directories private to this account.
const PRIVATE: u32 = 0o700;

/// Descend from the common directory one component at a time.
/// No recovery reader may create a missing queue just to inspect it.
pub(crate) fn open_claims(
    common: &Path,
    create: bool,
) -> std::io::Result<File> {
    let mut parent = open_root(common)?;
    for name in Path::new(CLAIM_FOLDER) {
        if create && make_directory_at(&parent, name, PRIVATE)? {
            parent.sync_all()?;
        }
        let held = open_directory_at(&parent, name)?;
        let facts = held.metadata()?;
        if facts.uid() != rustix::process::geteuid().as_raw() || facts.mode() & 0o777 != PRIVATE {
            return Err(Error::new(
                ErrorKind::PermissionDenied,
                format!(
                    "the staging claim path component {name:?} must belong to this account with mode {PRIVATE:04o}"
                ),
            ));
        }
        parent = held;
    }
    return Ok(parent);
}

/// Hold just this GUID's file while comparing and changing a standing claim.
/// An atomic replacement changes the inode, so recheck the name after taking
/// the nonblocking lock. Another removal or sweep never waits for this one.
pub(crate) fn hold_claim(
    claims: &File,
    guid: DatasetGuid,
) -> Result<Option<File>, String> {
    let name = staging_claim_name(guid);
    let held = match open_file_at(claims, OsStr::new(&name)) {
        Ok(held) => held,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("could not open the staging claim {name}: {error}")),
    };
    let facts = held.metadata().map_err(|error| return error.to_string())?;
    if !facts.is_file()
        || facts.uid() != rustix::process::geteuid().as_raw()
        || facts.nlink() != 1
        || facts.mode() & 0o022 != 0
    {
        return Err(format!(
            "the staging claim {name} must be a single plain file owned and writable only by this account"
        ));
    }
    held.try_lock()
        .map_err(|error| return format!("could not reserve staging claim {name}: {error}"))?;
    let current =
        entry_metadata_at(claims, OsStr::new(&name)).map_err(|error| return error.to_string())?;
    if (current.dev(), current.ino()) != (facts.dev(), facts.ino()) {
        return Err(format!(
            "the staging claim {name} changed while it was being opened"
        ));
    }
    return Ok(Some(held));
}

/// An unparseable token proves no death. The general copy queue uses a
/// different recovery rule for its own old records.
pub(crate) fn owner_has_ended(
    claim: &StagingClaim,
    path: &Path,
) -> Result<bool, String> {
    if CopyOwner::from_token(&claim.owner).is_none() {
        return Err(format!("the owner of {} is unreadable", path.display()));
    }
    return token_owner_is_dead(Some(&claim.owner), path).map_err(|error| return error.0);
}

/// The cache pin must already have been verified against this same open directory.
/// Use the canonical GUID for every final name. A standing unclaimed folder is
/// legacy evidence, never proof that this removal created it.
pub(crate) fn prepare_claim(
    common: &Path,
    cache: &File,
    guid: DatasetGuid,
    nonce: &str,
) -> Result<(), String> {
    let claims = open_claims(common, true).map_err(|error| {
        return format!(
            "could not open {} for the staging claim: {error}",
            common.join(CLAIM_FOLDER).display()
        );
    })?;
    let name = staging_folder_name(guid);
    let pending = format!(".{name}.preparing");
    let owner = current_copy_owner()
        .map_err(|error| return error.0)?
        .token();
    let held = hold_claim(&claims, guid)?;
    let previous = read_claim(&claims, guid).map_err(|refusal| return refusal.message())?;
    if held.is_some() != previous.is_some() {
        return Err(format!(
            "the claim for {name} changed before the unmount request"
        ));
    }
    if let Some(claim) = &previous
        && claim.owner != owner
        && !owner_has_ended(claim, &staging_claim_path(common, guid))?
    {
        return Err(format!(
            "another removal still owns the staging folder {name}"
        ));
    }
    match open_directory_at(cache, OsStr::new(&name)) {
        Ok(folder) => {
            let Some(mut claim) = previous else {
                return Ok(());
            };
            check_identity(&folder, &claim.identity, &name)?;
            claim.nonce = String::from(nonce);
            claim.owner = owner;
            return write_claim(&claims, &claim).map_err(|refusal| return refusal.message());
        }
        Err(error) if error.raw_os_error() == Some(libc::EXDEV) => {
            // Only the root handler can recover the original from its file handle.
            // Never take the mounted clone's visible inode for the folder beneath it.
            let Some(mut claim) = previous else {
                return Ok(());
            };
            let text = read_record_text(cache, guid)
                .map_err(|refusal| return refusal.message())?
                .ok_or_else(|| {
                    return format!("a mount covers {name} and no staged record describes it");
                })?;
            let record =
                record_from_text(&text, guid).map_err(|refusal| return refusal.message())?;
            if record.identity != claim.identity {
                return Err(format!(
                    "the staged record and claim for {name} identify different folders"
                ));
            }
            claim.nonce = String::from(nonce);
            claim.owner = owner;
            return write_claim(&claims, &claim).map_err(|refusal| return refusal.message());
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
        let folder = open_directory_at(cache, OsStr::new(&pending))
            .map_err(|error| return format!("the staging folder {name} is absent and its preparation cannot be verified: {error}"))?;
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
        let made = make_directory_at(cache, OsStr::new(&pending), PRIVATE)
            .map_err(|error| return format!("could not prepare {name}: {error}"))?;
        if !made {
            return Err(format!(
                "an unclaimed entry {pending} already exists. Leave it in place and inspect the interrupted removal"
            ));
        }
        clear_inherited_group_bit(cache, OsStr::new(&pending), PRIVATE).map_err(|error| {
            return format!("could not prepare {pending} for the handler: {error}");
        })?;
        open_directory_at(cache, OsStr::new(&pending)).map_err(|error| return error.to_string())?
    };
    let identity = StagedFolderIdentity::of(&folder).map_err(|refusal| return refusal.message())?;
    if identity.mode != PRIVATE || identity.owner != rustix::process::geteuid().as_raw() {
        return Err(format!(
            "the prepared staging folder {pending} must belong to this account with mode {PRIVATE:04o}"
        ));
    }
    let claim = StagingClaim {
        guid,
        nonce: String::from(nonce),
        owner,
        identity,
    };
    write_claim(&claims, &claim).map_err(|refusal| return refusal.message())?;
    rename_at(cache, OsStr::new(&pending), cache, OsStr::new(&name), false).map_err(|error| {
        return format!("could not publish {name} without replacing another entry: {error}");
    })?;
    cache.sync_all().map_err(|error| {
        return format!("could not sync the staging folder name {name}: {error}");
    })?;
    let published =
        open_directory_at(cache, OsStr::new(&name)).map_err(|error| return error.to_string())?;
    return check_identity(&published, &claim.identity, &name);
}

/// The identity includes birth time when available. A device change is a
/// refusal here even if the inode number happens to agree.
fn check_identity(
    folder: &File,
    expected: &StagedFolderIdentity,
    name: &str,
) -> Result<(), String> {
    let found = StagedFolderIdentity::of(folder).map_err(|refusal| return refusal.message())?;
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
