//! What:
//!  The staged-folder record's file:
//!  the names it is written under,
//!  its atomic write through the `~/.cache` descriptor,
//!  and its bounded,
//!  no-follow read.
//! Why:
//!  The handler writes the record before the first bind,
//!  as one temporary file renamed over the final name,
//!  so a reader sees one whole record or the one before it
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The staged-folder record").
//!  A name swapped for a pipe or a link cannot redirect the read,
//!  because the bytes come from an open handle that followed no link and the
//!  file has a size bound.
//!  The file's calls sit apart from the record's fields and its text,
//!  so a reader of the write sees the order of the calls and nothing else.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! writeStagedFolderRecord(cache, record);           // one atomic rename
//! const text = readRecordText(cache, guid);
//! ```

use super::staging_folder_name::{
    staging_record_name,
    staging_temporary_name,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_error::StagedFolderRefusal;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::MAXIMUM_RECORD_BYTES;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::StagedFolderRecord;
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};

/// The record under the account's cache must remain readable after the root handler exits.
/// See "The staged-folder record" in `doc/planning/cli-git-zfs-staging-under-cache-design.md`.
const STAGED_RECORD_MODE: u32 = 0o644;

/// The names a record is written under.
fn names(guid: DatasetGuid) -> (OsString, OsString) {
    return (
        OsString::from(staging_temporary_name(guid)),
        OsString::from(staging_record_name(guid)),
    );
}

/// What:
///  Write one record atomically through the `~/.cache` descriptor:
///  a temporary name created exclusively,
///  written and synced,
///  renamed over the final name,
///  and the folder synced.
/// Why:
///  A reader sees the whole record of one write or the one before it,
///  and a killed writer leaves only the temporary name the next write replaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeStagedFolderRecord(cache, record);
/// ```
///
/// # Errors
/// The temporary file could not be created, given its required permissions or written,
/// the rename refused,
/// or the folder could not be synced.
pub fn write_record(
    cache: &std::fs::File,
    record: &StagedFolderRecord,
) -> Result<(), StagedFolderRefusal> {
    let (temporary, final_name): (OsString, OsString) = names(record.guid);
    let _stale =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::remove_at(cache, temporary.as_os_str(), false);
    let mut file: std::fs::File =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::create_file_at(cache, temporary.as_os_str(), STAGED_RECORD_MODE)
            .map_err(|error| {
            return StagedFolderRefusal::Unreadable {
                path: temporary.to_string_lossy().to_string(),
                reason: error.to_string(),
            };
        })?;
    // Set the mode on the new descriptor before writing. A service umask can narrow the creation request.
    file.set_permissions(std::fs::Permissions::from_mode(STAGED_RECORD_MODE))
        .map_err(|error| {
            return StagedFolderRefusal::Unreadable {
                path: temporary.to_string_lossy().to_string(),
                reason: format!(
                    "could not set the staged record mode to {STAGED_RECORD_MODE:04o}: {error}"
                ),
            };
        })?;
    file.write_all(record.encode().as_bytes())
        .map_err(|error| {
            return StagedFolderRefusal::Unreadable {
                path: temporary.to_string_lossy().to_string(),
                reason: error.to_string(),
            };
        })?;
    file.sync_all().map_err(|error| {
        return StagedFolderRefusal::Unreadable {
            path: temporary.to_string_lossy().to_string(),
            reason: error.to_string(),
        };
    })?;
    drop(file);
    crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::rename_at(
        cache,
        temporary.as_os_str(),
        cache,
        final_name.as_os_str(),
        true,
    )
    .map_err(|error| {
        return StagedFolderRefusal::Unreadable {
            path: final_name.to_string_lossy().to_string(),
            reason: error.to_string(),
        };
    })?;
    return cache.sync_all().map_err(|error| {
        return StagedFolderRefusal::Unreadable {
            path: String::from("~/.cache"),
            reason: error.to_string(),
        };
    });
}

/// What:
///  Read the record beside one GUID's folder,
///  or nothing when the name is absent or is not a plain file.
/// Why:
///  The reader takes the bytes from an open handle that followed no link and
///  refuses a file past the record's bound,
///  so a name swapped for a pipe or a link cannot redirect the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reading = readRecord(cache, guid); // { kind: 'absent' | 'text' | 'unreadable' }
/// ```
pub fn read_record_text(
    cache: &std::fs::File,
    guid: DatasetGuid,
) -> Result<Option<String>, StagedFolderRefusal> {
    return read_record_from(cache, guid, None);
}

/// A report can describe a record with uncertain provenance. Deleting
/// anything on its authority needs the handler's writer and file mode on
/// the very descriptor whose contents are read, even in a user-owned cache.
pub(super) fn read_record_from(
    cache: &std::fs::File,
    guid: DatasetGuid,
    writer: Option<u32>,
) -> Result<Option<String>, StagedFolderRefusal> {
    let name: OsString = OsString::from(staging_record_name(guid));
    let file: std::fs::File =
        match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_file_at(cache, name.as_os_str()) {
            Ok(file) => file,
            Err(error) if error.raw_os_error() == Some(libc::ENOENT) => return Ok(None),
            Err(error) => {
                return Err(StagedFolderRefusal::Unreadable {
                    path: name.to_string_lossy().to_string(),
                    reason: error.to_string(),
                });
            }
        };
    let facts: std::fs::Metadata = file.metadata().map_err(|error| {
        return StagedFolderRefusal::Unreadable {
            path: name.to_string_lossy().to_string(),
            reason: error.to_string(),
        };
    })?;
    if let Some(uid) = writer
        && (!facts.is_file()
            || facts.uid() != uid
            || facts.nlink() != 1
            || facts.mode() & 0o7777 != STAGED_RECORD_MODE)
    {
        return Err(StagedFolderRefusal::Unreadable {
            path: name.to_string_lossy().to_string(),
            reason: format!(
                "cleanup needs a single plain file from user ID {uid} with mode {STAGED_RECORD_MODE:04o}. Found owner {}, mode {:04o} and {} links",
                facts.uid(),
                facts.mode() & 0o7777,
                facts.nlink()
            ),
        });
    }
    if facts.len() > MAXIMUM_RECORD_BYTES {
        return Err(StagedFolderRefusal::TooLarge {
            bytes: facts.len(),
            bound: MAXIMUM_RECORD_BYTES,
        });
    }
    let mut bytes: Vec<u8> = Vec::with_capacity(usize::try_from(facts.len()).unwrap_or(0));
    use std::io::Read;
    std::io::Read::take(&file, MAXIMUM_RECORD_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(|error| {
            return StagedFolderRefusal::Unreadable {
                path: name.to_string_lossy().to_string(),
                reason: error.to_string(),
            };
        })?;
    if bytes.len() as u64 > MAXIMUM_RECORD_BYTES {
        return Err(StagedFolderRefusal::TooLarge {
            bytes: bytes.len() as u64,
            bound: MAXIMUM_RECORD_BYTES,
        });
    }
    return match std::str::from_utf8(bytes.as_slice()) {
        Ok(text) => Ok(Some(String::from(text))),
        Err(_) => Err(StagedFolderRefusal::Malformed {
            said: String::from("the file is not UTF-8 text"),
        }),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "staged_folder_record_tests.rs"]
mod tests;
