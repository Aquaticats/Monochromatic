//! What:
//!  The staging claim's file in its folder:
//!  the atomic write of one claim,
//!  and the bounded read that gives one back or none.
//! Why:
//!  A claim is written under a temporary name and renamed into place,
//!  so a reader never meets half a claim,
//!  and every read stops at the claim's own bound
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The staging claim").
//!  The file's own calls stand apart from the claim's facts and from the
//!  reader of its text,
//!  so the route that touches the folder is read in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeClaim(directory, claim); const read = readClaim(directory, guid); // the claim, or undefined
//! ```

use super::staging_claim::{
    ClaimRefusal,
    MAXIMUM_CLAIM_BYTES,
    StagingClaim,
};
use super::staging_claim_text::claim_from_text;
use super::staging_folder_name::staging_claim_name;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use std::ffi::OsString;
use std::io::Write;

/// Write one claim atomically in its folder.
pub fn write_claim(
    directory: &std::fs::File,
    claim: &StagingClaim,
) -> Result<(), ClaimRefusal> {
    let temporary: OsString = OsString::from(format!("{}.tmp", staging_claim_name(claim.guid)));
    let final_name: OsString = OsString::from(staging_claim_name(claim.guid));
    let _stale =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at(directory, temporary.as_os_str(), false);
    let mut file: std::fs::File = crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::create_file_at(
        directory,
        temporary.as_os_str(),
        0o644,
    )
    .map_err(|error| {
        return ClaimRefusal::Unreadable {
            path: temporary.to_string_lossy().to_string(),
            reason: error.to_string(),
        };
    })?;
    file.write_all(claim.encode().as_bytes()).map_err(|error| {
        return ClaimRefusal::Unreadable {
            path: temporary.to_string_lossy().to_string(),
            reason: error.to_string(),
        };
    })?;
    file.sync_all().map_err(|error| {
        return ClaimRefusal::Unreadable {
            path: temporary.to_string_lossy().to_string(),
            reason: error.to_string(),
        };
    })?;
    drop(file);
    crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::rename_at(
        directory,
        temporary.as_os_str(),
        directory,
        final_name.as_os_str(),
        true,
    )
    .map_err(|error| {
        return ClaimRefusal::Unreadable {
            path: final_name.to_string_lossy().to_string(),
            reason: error.to_string(),
        };
    })?;
    return directory.sync_all().map_err(|error| {
        return ClaimRefusal::Unreadable {
            path: String::from("the claim's folder"),
            reason: error.to_string(),
        };
    });
}

/// Read one claim file,
/// or nothing when it is absent.
pub fn read_claim(
    directory: &std::fs::File,
    guid: DatasetGuid,
) -> Result<Option<StagingClaim>, ClaimRefusal> {
    let name: OsString = OsString::from(staging_claim_name(guid));
    let file: std::fs::File =
        match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_file_at(directory, name.as_os_str()) {
            Ok(file) => file,
            Err(error) if error.raw_os_error() == Some(libc::ENOENT) => return Ok(None),
            Err(error) => {
                return Err(ClaimRefusal::Unreadable {
                    path: name.to_string_lossy().to_string(),
                    reason: error.to_string(),
                });
            }
        };
    let facts: std::fs::Metadata = file.metadata().map_err(|error| {
        return ClaimRefusal::Unreadable {
            path: name.to_string_lossy().to_string(),
            reason: error.to_string(),
        };
    })?;
    if facts.len() > MAXIMUM_CLAIM_BYTES {
        return Err(ClaimRefusal::TooLarge {
            bytes: facts.len(),
            bound: MAXIMUM_CLAIM_BYTES,
        });
    }
    use std::io::Read;
    let mut bytes: Vec<u8> = Vec::new();
    std::io::Read::take(&file, MAXIMUM_CLAIM_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| {
            return ClaimRefusal::Unreadable {
                path: name.to_string_lossy().to_string(),
                reason: error.to_string(),
            };
        })?;
    if bytes.len() as u64 > MAXIMUM_CLAIM_BYTES {
        return Err(ClaimRefusal::TooLarge {
            bytes: bytes.len() as u64,
            bound: MAXIMUM_CLAIM_BYTES,
        });
    }
    let text: &str =
        crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::compact_json_records::decode_fatal(bytes.as_slice()).ok_or_else(|| {
            return ClaimRefusal::Malformed {
                said: String::from("the file is not UTF-8 text"),
            };
        })?;
    return claim_from_text(text, guid).map(Some);
}
