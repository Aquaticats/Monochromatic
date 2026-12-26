//! What:
//!  Where one repository's origin cleanup records live,
//!  the name grammar that tells a record from a foreign entry and from a staging name,
//!  the listing a command makes once,
//!  and the read that checks the folder's and the file's owner and mode first.
//! Why:
//!  The record outlives the worktree,
//!  its registration and its folder,
//!  so it sits in the common Git directory's wrapper folder beside the binding's home
//!  (`doc/planning/cli-git-zfs-origin-cleanup-record-design.md`,
//!  "The cleanup folder" and "The name grammar and the key").
//!  The look destroys a snapshot on a record's word,
//!  so it refuses a record,
//!  a folder or an entry it cannot prove is this account's,
//!  which catches a mistake rather than an attack:
//!  the account is trusted under this route's threat model.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const folder = originCleanupsFolder(commonDir);
//! const names = listRecordNames(folder); // { records, foreign, staging }
//! const record = readTheCleanupRecord(commonDir, name);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::is_a_staging_name;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::wrapper_folder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_bounds::ORIGIN_CLEANUP_MAXIMUM_BYTES;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_parse::parse_the_record;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::OriginCleanupRecord;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_refusal::{
    CleanupRefusal,
    CleanupRefusalCause,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::{
    ORIGIN_CLEANUP_NAME_BYTES,
    ORIGIN_CLEANUPS_FOLDER,
    ORIGIN_SNAPSHOT_PREFIX,
};
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Which file one record acquisition read,
///  as its device,
///  its inode,
///  its size and when it was written.
/// Why:
///  Retiring a record by name after an attempt must keep a newer file another command published under that name.
///  A file system hands a freed inode to the next file it makes,
///  so the inode alone takes the newer record for the listed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileIdentity = { device: number; inode: number; size: number; modified?: Date };
/// ```
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) struct FileIdentity {
    /// The filesystem's device number.
    pub(crate) device: u64,
    /// The file's inode number on that device.
    pub(crate) inode: u64,
    /// The file's length in bytes.
    pub(crate) size: u64,
    /// When the file's bytes were last written,
    /// `None` where the file system records no such time.
    pub(crate) modified: Option<std::time::SystemTime>,
}

/// What:
///  The identity of metadata read from an open file or a name.
/// Why:
///  Acquisition records the open handle's own identity so retirement can tell the accepted file from a replacement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fileIdentityOf = (metadata) => ({
///   device: metadata.dev, inode: metadata.ino, size: metadata.size, modified: metadata.mtime,
/// });
/// ```
pub(crate) fn file_identity_of(metadata: &std::fs::Metadata) -> FileIdentity {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        return FileIdentity {
            device: metadata.dev(),
            inode: metadata.ino(),
            size: metadata.len(),
            modified: metadata.modified().ok(),
        };
    }
    #[cfg(not(unix))]
    {
        return FileIdentity {
            device: 0,
            inode: 0,
            size: metadata.len(),
            modified: metadata.modified().ok(),
        };
    }
}

/// What:
///  Whether two identities name one inode of one file system,
///  whatever bytes it holds.
/// Why:
///  Another inode is another file at once.
///  The same inode with other bytes is a replacement or a damaged record,
///  and only reading it tells which.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standsAtTheSameInode = (one, other) => one.device === other.device && one.inode === other.inode;
/// ```
pub(super) fn stands_at_the_same_inode(
    one: FileIdentity,
    other: FileIdentity,
) -> bool {
    return one.device == other.device && one.inode == other.inode;
}

/// What:
///  Refuse metadata that is no directory this account owns with its private mode.
/// Why:
///  Both the existing folder check and a listed record's acquisition apply the same owner and mode rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkPrivateFolderMetadata(metadata, owner);
/// ```
pub(super) fn check_a_private_folders_metadata(
    metadata: &std::fs::Metadata,
    owner: u32,
) -> Result<(), CleanupRefusal> {
    if !metadata.is_dir() {
        return Err(CleanupRefusal::at(
            CleanupRefusalCause::NotARegularFile,
            "folder",
            String::from("not a directory"),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let mode: u32 = metadata.mode() & 0o777;
        if mode != 0o700 {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::NotThisAccounts,
                "folder",
                format!("mode {mode:04o}"),
            ));
        }
        if metadata.uid() != owner {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::NotThisAccounts,
                "folder",
                format!("owner {}", metadata.uid()),
            ));
        }
    }
    #[cfg(not(unix))]
    drop(owner);
    return Ok(());
}

/// The refusal a folder read error becomes.
pub(super) fn the_folder_could_not_be_read(error: std::io::Error) -> CleanupRefusal {
    return CleanupRefusal::at(CleanupRefusalCause::Unreadable, "folder", error.to_string());
}

/// The refusal a record file read error becomes.
pub(super) fn the_file_could_not_be_read(error: std::io::Error) -> CleanupRefusal {
    return CleanupRefusal::at(CleanupRefusalCause::Unreadable, "file", error.to_string());
}

/// The refusal a common directory read error becomes.
fn the_common_directory_could_not_be_read(error: std::io::Error) -> CleanupRefusal {
    return CleanupRefusal::at(
        CleanupRefusalCause::Unreadable,
        "common directory",
        error.to_string(),
    );
}

/// The folder one repository's origin cleanup records live in.
pub fn origin_cleanups_folder(common_dir: &Path) -> PathBuf {
    return wrapper_folder(common_dir).join(ORIGIN_CLEANUPS_FOLDER);
}

/// Whether one entry's name is a record this reader reads:
/// the prefix and the add's 32 lowercase hexadecimal digits,
/// and nothing else.
pub fn is_a_record_name(name: &str) -> bool {
    if name.len() != ORIGIN_CLEANUP_NAME_BYTES {
        return false;
    }
    let Some(digits) = name.strip_prefix(ORIGIN_SNAPSHOT_PREFIX) else {
        return false;
    };
    for digit in digits.chars() {
        if !(digit.is_ascii_digit() || ('a'..='f').contains(&digit)) {
            return false;
        }
    }
    return true;
}

/// What:
///  What one listing found:
///  the records this reader reads,
///  the entries that are no record of this family,
///  and this package's staging names.
/// Why:
///  A command pays one open and one listing while nothing is owed,
///  and a foreign entry is reported and never read,
///  which is the rule the three records share.
///  The question "is this name a staging name" is the one the maker's own test answers,
/// `waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::is_a_staging_name`,
///  because this folder's only writer publishes through `staging_beside`.
/// A second test here would be a second answer to one question,
///  and a looser one would take a name of a person's for a staging file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Listing = { records: string[]; foreign: string[]; staging: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CleanupListing {
    /// The record names,
    /// sorted.
    pub records: Vec<String>,
    /// The entries that are no record and no staging name.
    pub foreign: Vec<String>,
    /// The staging names a killed writer left.
    pub staging: Vec<String>,
    /// Keep a failed metadata read with the one name it affects.
    pub(crate) identities: BTreeMap<String, Result<FileIdentity, CleanupRefusal>>,
}

impl CleanupListing {
    /// Whether the folder holds nothing this family wrote.
    pub fn is_empty(&self) -> bool {
        return self.records.is_empty() && self.foreign.is_empty() && self.staging.is_empty();
    }
}

/// What:
///  One folder's listing,
///  or nothing at all when the folder is not there.
/// Why:
///  A repository that never removed a ZFS clone has no folder,
///  and the look ends there rather than reporting an error.
///
/// # Throws
/// A folder that cannot be listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listing = listTheOriginCleanups(commonDir); // undefined when the folder is absent
/// ```
pub fn list_the_origin_cleanups(
    common_dir: &Path
) -> Result<Option<CleanupListing>, CleanupRefusal> {
    return list_with_metadata(common_dir, std::fs::DirEntry::metadata);
}

/// Separate reading an entry's metadata from reading the list of names.
/// A control can fail only one of those reads while using a real directory.
pub(crate) fn list_with_metadata(
    common_dir: &Path,
    metadata_of: impl Fn(&std::fs::DirEntry) -> std::io::Result<std::fs::Metadata>,
) -> Result<Option<CleanupListing>, CleanupRefusal> {
    let folder: PathBuf = origin_cleanups_folder(common_dir);
    let entries: std::fs::ReadDir = match std::fs::read_dir(folder.as_path()) {
        Ok(listed) => listed,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(the_folder_could_not_be_read(error)),
    };
    let mut listing: CleanupListing = CleanupListing {
        records: Vec::new(),
        foreign: Vec::new(),
        staging: Vec::new(),
        identities: BTreeMap::new(),
    };
    for listed in entries {
        let held: std::fs::DirEntry = listed.map_err(the_folder_could_not_be_read)?;
        let name: String = held.file_name().to_string_lossy().into_owned();
        if is_a_record_name(name.as_str()) {
            let identity = match metadata_of(&held) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => Err(the_file_could_not_be_read(error)),
                Ok(found) => Ok(file_identity_of(&found)),
            };
            listing.identities.insert(name, identity);
        } else if is_a_staging_name(name.as_str()) {
            listing.staging.push(name);
        } else {
            listing.foreign.push(name);
        }
    }
    listing.records.extend(listing.identities.keys().cloned());
    listing.foreign.sort();
    listing.staging.sort();
    return Ok(Some(listing));
}

/// What:
///  One record's bytes as its value,
///  after the folder's owner and mode and the file's own are checked.
/// Why:
///  The file decides what a destroy may target,
///  and a mistake there is not recoverable,
///  so a folder or a record another account owns is refused before a byte is read.
///
/// # Throws
/// The folder or file that is not this account's,
/// the read that failed,
/// or the grammar's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = readTheCleanupRecord(commonDir, name);
/// ```
pub fn read_the_cleanup_record(
    common_dir: &Path,
    name: &str,
) -> Result<OriginCleanupRecord, CleanupRefusal> {
    if !is_a_record_name(name) {
        return Err(CleanupRefusal::at(
            CleanupRefusalCause::NotCanonical,
            "name",
            String::from(name),
        ));
    }
    let owner: u32 = common_directory_owner(common_dir)?;
    let folder: PathBuf = origin_cleanups_folder(common_dir);
    check_the_private_folder(folder.as_path(), owner)?;
    let path: PathBuf = folder.join(name);
    check_the_private_file(path.as_path(), owner)?;
    let bytes: Vec<u8> = std::fs::read(path.as_path()).map_err(the_file_could_not_be_read)?;
    let record: OriginCleanupRecord = parse_the_record(bytes.as_slice())?;
    if record.origin_snapshot != name {
        return Err(CleanupRefusal::at(
            CleanupRefusalCause::NotCanonical,
            "originSnapshot",
            format!("`{}` in a file named `{name}`", record.origin_snapshot),
        ));
    }
    return Ok(record);
}

/// What:
///  One record when one stands,
///  and nothing when the folder or the file is not there.
/// Why:
///  A plan whose head is gone and a folder with no record is the healthy state after a finished cleanup,
///  and a caller that had to branch on a name it cannot read would turn a permission error into
///  an absence sooner or later.
///
/// # Throws
/// The record that is there and does not read,
/// and never an absent one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = anExistingCleanupRecord(commonDir, name); // undefined when none stands
/// ```
pub fn an_existing_cleanup_record(
    common_dir: &Path,
    name: &str,
) -> Result<Option<OriginCleanupRecord>, CleanupRefusal> {
    let path: PathBuf = origin_cleanups_folder(common_dir).join(name);
    match std::fs::symlink_metadata(path.as_path()) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(the_file_could_not_be_read(error)),
        Ok(_) => {}
    }
    return read_the_cleanup_record(common_dir, name).map(Some);
}

/// The account that owns the common Git directory.
pub fn common_directory_owner(common_dir: &Path) -> Result<u32, CleanupRefusal> {
    let metadata: std::fs::Metadata =
        std::fs::metadata(common_dir).map_err(the_common_directory_could_not_be_read)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        return Ok(metadata.uid());
    }
    #[cfg(not(unix))]
    {
        drop(metadata);
        return Ok(0);
    }
}

/// Refuse a folder that is not the common directory's owner's `0700` folder.
///
/// # Throws
/// The mode or the owner that differs.
pub fn check_the_private_folder(
    folder: &Path,
    owner: u32,
) -> Result<(), CleanupRefusal> {
    let metadata: std::fs::Metadata =
        std::fs::metadata(folder).map_err(the_folder_could_not_be_read)?;
    return check_a_private_folders_metadata(&metadata, owner);
}

/// What:
///  Refuse metadata that is no regular file this account owns and only it may write.
/// Why:
///  An open handle's own metadata is the only kind a swap between the check and the read cannot change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkPrivateFileMetadata(path, metadata, owner);
/// ```
pub(super) fn check_a_private_files_metadata(
    path: &Path,
    metadata: &std::fs::Metadata,
    owner: u32,
) -> Result<(), CleanupRefusal> {
    if !metadata.is_file() {
        return Err(CleanupRefusal::at(
            CleanupRefusalCause::NotARegularFile,
            "file",
            path.display().to_string(),
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if metadata.uid() != owner {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::NotThisAccounts,
                "file",
                format!("owner {}", metadata.uid()),
            ));
        }
        let mode: u32 = metadata.mode() & 0o777;
        if mode & 0o022 != 0 {
            return Err(CleanupRefusal::at(
                CleanupRefusalCause::NotThisAccounts,
                "file",
                format!("mode {mode:04o}"),
            ));
        }
    }
    #[cfg(not(unix))]
    drop(owner);
    return Ok(());
}

/// Refuse a file that is no regular file this account owns and only it may write.
///
/// # Throws
/// The kind,
/// the owner or the mode that differs.
pub fn check_the_private_file(
    path: &Path,
    owner: u32,
) -> Result<(), CleanupRefusal> {
    let metadata: std::fs::Metadata =
        std::fs::symlink_metadata(path).map_err(the_file_could_not_be_read)?;
    return check_a_private_files_metadata(path, &metadata, owner);
}

/// The most bytes one record's file may hold,
/// which is the parser's own bound.
pub const RECORD_MAXIMUM_BYTES: u64 = ORIGIN_CLEANUP_MAXIMUM_BYTES;

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "origin_cleanup_reading_tests.rs"]
mod tests;
