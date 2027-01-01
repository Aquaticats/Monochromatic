//! What:
//!  One listed origin cleanup record read for a look after its command ran:
//!  the file's identity,
//!  the record it carries,
//!  and the absence an entry retired between the listing and this read answers.
//! Why:
//!  A worktree command lists the record names before Git runs and reads them after,
//!  so a sibling command can finish the cleanup and retire the file in between.
//!  The retired entry is absent on the positive proof of a missing name or folder,
//!  while a replacement under the same name keeps its file untouched,
//!  and every read error and malformed record stays a refusal.
//!  The identity of the open file lets the look retire only the record it acquired
//!  and keep a newer file another command published under the same name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const read = acquireAListedCleanupRecord(commonDir, name, listedIdentity);
//! folder.removeOnly(name, read.identity);
//! folder.publishKeepingAnother(next, read.identity);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_read_with_the_reason_it_was_refused::{
    ReadRefusal,
    open_regular_file,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_bounds::ORIGIN_CLEANUP_MAXIMUM_BYTES;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_parse::parse_the_record;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::{
    FileIdentity,
    check_a_private_files_metadata,
    check_a_private_folders_metadata,
    common_directory_owner,
    file_identity_of,
    is_a_record_name,
    origin_cleanups_folder,
    stands_at_the_same_inode,
    the_file_could_not_be_read,
    the_folder_could_not_be_read,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_refusal::{
    CleanupRefusal,
    CleanupRefusalCause,
};
use std::io::Read;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What one listed entry read found:
///  the record,
///  a retired name,
///  or a replacement file.
/// Why:
///  The look acts only on the file the listing named,
///  sees a retired entry as absent,
///  and keeps a replacement untouched because its record was not the one listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListedRecordRead =
///   | { kind: 'record'; record: OriginCleanupRecord; identity: FileIdentity }
///   | { kind: 'retired' }
///   | { kind: 'replaced' };
/// ```
#[derive(Debug)]
pub(crate) enum ListedRecordRead {
    /// The listed file still stood and held this record.
    Record {
        /// The record the file held.
        record: Box<OriginCleanupRecord>,
        /// Which file the record was read from.
        identity: FileIdentity,
        /// Keep the exact inode alive through the last operation on its name.
        file: std::fs::File,
    },
    /// The listed entry was gone before this read.
    Retired,
    /// Another file now stands under the listed name.
    Replaced,
}

/// What:
///  Whether the cleanup folder stands and is this account's private folder.
/// Why:
///  A listed record whose folder was retired before its acquisition is absent,
///  not a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const present = checkAListedFolder(folder, owner);
/// ```
fn check_a_listed_folder(
    folder: &Path,
    owner: u32,
) -> Result<bool, CleanupRefusal> {
    let metadata: std::fs::Metadata = match std::fs::metadata(folder) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(the_folder_could_not_be_read(error)),
        Ok(found) => found,
    };
    check_a_private_folders_metadata(&metadata, owner)?;
    return Ok(true);
}

/// What:
///  The record file opened without following a link and validated from its open handle.
/// Why:
///  A missing name is positive proof another command retired it,
///  and the handle keeps a swap from redirecting the bytes the parser reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const opened = openAPrivateRecord(path, owner); // undefined when retired
/// ```
fn open_a_private_record(
    path: &Path,
    owner: u32,
) -> Result<Option<(std::fs::File, std::fs::Metadata)>, CleanupRefusal> {
    let file: std::fs::File = match open_regular_file(path) {
        Ok(opened) => opened,
        Err(ReadRefusal::Missing) => return Ok(None),
        Err(ReadRefusal::NotRegular) => {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::NotARegularFile,
                "file",
                path.display().to_string(),
            ));
        }
        Err(ReadRefusal::TooLarge) => {
            return Err(CleanupRefusal::of(
                CleanupRefusalCause::Oversized,
                String::from("the record exceeds its bound"),
            ));
        }
        Err(ReadRefusal::Io(error)) => return Err(the_file_could_not_be_read(error)),
    };
    let metadata: std::fs::Metadata = file.metadata().map_err(the_file_could_not_be_read)?;
    check_a_private_files_metadata(path, &metadata, owner)?;
    return Ok(Some((file, metadata)));
}

/// What:
///  One listed record read from its open file,
///  or the retirement or replacement that replaced it.
/// Why:
///  A command lists names before Git runs and reads them after,
///  so a sibling command can retire a record or publish a replacement in between;
///  only the listed file is read,
///  every bad file stays a refusal,
///  and neither an absent name nor another file is acted on.
///
/// # Throws
/// The folder,
/// file,
/// grammar,
/// or name disagreement that refused the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = acquireAListedCleanupRecord(commonDir, name, listedIdentity);
/// ```
pub(crate) fn acquire_a_listed_cleanup_record(
    common_dir: &Path,
    name: &str,
    reading: &Result<FileIdentity, CleanupRefusal>,
) -> Result<ListedRecordRead, CleanupRefusal> {
    let listed: FileIdentity = reading.clone()?;
    return acquire_a_cleanup_record(common_dir, name, Some(listed));
}

/// What:
///  The record currently named by `name`,
///  opened for one writer that has no earlier listing.
/// Why:
///  A removal's own origin attempt reads the record after its clone and head are gone,
///  so it acquires whatever file stands under its own snapshot's name before it claims it.
///
/// # Throws
/// The folder,
/// file,
/// grammar,
/// or name disagreement that refused the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = acquireTheCurrentCleanupRecord(commonDir, name);
/// ```
pub(crate) fn acquire_the_current_cleanup_record(
    common_dir: &Path,
    name: &str,
) -> Result<ListedRecordRead, CleanupRefusal> {
    return acquire_a_cleanup_record(common_dir, name, None);
}

/// What:
///  One record read from its open file,
///  optionally only when it is the listed file.
/// Why:
///  The look matches a listed inode and the removal accepts the current one,
///  and both read the record bytes only from the opened handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const read = acquireACleanupRecord(commonDir, name, listedIdentity);
/// ```
fn acquire_a_cleanup_record(
    common_dir: &Path,
    name: &str,
    listed: Option<FileIdentity>,
) -> Result<ListedRecordRead, CleanupRefusal> {
    if !is_a_record_name(name) {
        return Err(CleanupRefusal::at(
            CleanupRefusalCause::NotCanonical,
            "name",
            String::from(name),
        ));
    }
    let owner: u32 = common_directory_owner(common_dir)?;
    let folder: PathBuf = origin_cleanups_folder(common_dir);
    if !check_a_listed_folder(folder.as_path(), owner)? {
        return Ok(ListedRecordRead::Retired);
    }
    let path: PathBuf = folder.join(name);
    let named: std::fs::Metadata = match std::fs::symlink_metadata(path.as_path()) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(ListedRecordRead::Retired);
        }
        Err(error) => return Err(the_file_could_not_be_read(error)),
        Ok(found) => found,
    };
    if let Some(expected) = listed
        && !stands_at_the_same_inode(file_identity_of(&named), expected)
    {
        return Ok(ListedRecordRead::Replaced);
    }
    let Some((file, metadata)) = open_a_private_record(path.as_path(), owner)? else {
        return Ok(ListedRecordRead::Retired);
    };
    let identity: FileIdentity = file_identity_of(&metadata);
    if let Some(expected) = listed
        && !stands_at_the_same_inode(identity, expected)
    {
        return Ok(ListedRecordRead::Replaced);
    }
    let mut bytes: Vec<u8> = Vec::new();
    (&file)
        .take(ORIGIN_CLEANUP_MAXIMUM_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(the_file_could_not_be_read)?;
    let record: OriginCleanupRecord = parse_the_record(bytes.as_slice())?;
    if record.origin_snapshot != name {
        return Err(CleanupRefusal::at(
            CleanupRefusalCause::NotCanonical,
            "originSnapshot",
            format!("`{}` in a file named `{name}`", record.origin_snapshot),
        ));
    }
    // What: The inode is the listed one and its bytes are not.
    // Why: The file system gave a removed record's inode to the record that came after it.
    // The bytes were read first,
    // so a listed record that was damaged where it stood is refused by name and never passed over.
    if let Some(expected) = listed
        && identity != expected
    {
        return Ok(ListedRecordRead::Replaced);
    }
    return Ok(ListedRecordRead::Record {
        record: Box::new(record),
        identity,
        file,
    });
}

/// What:
///  Reserve one record inode and confirm its name still holds the same file.
/// Why:
///  Two cleanup writers must not update the same record at once,
///  a competing writer skips the busy record immediately rather than waiting,
///  and a replacement or retirement leaves ownership unclear so the writer keeps it.
///
/// # Throws
/// The lock or name lookup error other than a busy lock or a missing name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimed = claimACleanupRecord(path, file, identity);
/// ```
pub(crate) fn claim_a_cleanup_record(
    path: &Path,
    file: &std::fs::File,
    identity: FileIdentity,
) -> Result<bool, CleanupRefusal> {
    match file.try_lock() {
        Ok(()) => {}
        Err(std::fs::TryLockError::WouldBlock) => return Ok(false),
        Err(std::fs::TryLockError::Error(error)) => {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::Unreadable,
                "file",
                error.to_string(),
            ));
        }
    }
    match std::fs::symlink_metadata(path) {
        Ok(current) if file_identity_of(&current) != identity => return Ok(false),
        Ok(_) => return Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::Unreadable,
                "file",
                error.to_string(),
            ));
        }
    }
}
