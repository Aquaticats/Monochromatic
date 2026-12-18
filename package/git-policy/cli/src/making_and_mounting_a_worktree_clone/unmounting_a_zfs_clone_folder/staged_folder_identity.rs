//! What:
//!  The five fields the route records for a staging folder:
//!  device,
//!  inode,
//!  birth time,
//!  owner and mode,
//!  read from the folder's own descriptor,
//!  and their field-by-field compare.
//! Why:
//!  The design says to check the target folder's recorded identity rather than its kind,
//!  and lists the fields every check compares
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Descriptor mount and unmount";
//!  `doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "What a writer can settle without asking").
//!  A folder the account replaced under the same name has another inode and often another birth time,
//!  so the compare names the field that moved rather than refusing "the folder changed".
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const identity = stagedFolderIdentityOf(fd); // { device, inode, birth, owner, mode }
//! const fields = identity.differences(recorded); // ['inode', 'birth']
//! ```

use super::staged_folder_error::StagedFolderRefusal;
use std::fs::File;
use std::os::unix::fs::MetadataExt;

/// What:
///  One staging folder's identity as its descriptor reports it.
/// Why:
///  The record keeps this,
///  the wrapper compares the folder with it before any removal,
///  and the handler compares the folder it opened with the one the record describes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedFolderIdentity = { device: bigint; inode: bigint; birth?: [number, number]; owner: number; mode: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StagedFolderIdentity {
    /// The device the folder is on.
    pub device: u64,
    /// The folder's inode.
    pub inode: u64,
    /// The folder's birth time in seconds and nanoseconds,
    /// when the filesystem reports one.
    pub birth: Option<(i64, u32)>,
    /// The folder's owner.
    pub owner: u32,
    /// The folder's permission bits,
    /// with the set-user-ID,
    /// set-group-ID and sticky bits.
    pub mode: u32,
}

/// What:
///  One identity field,
///  named as a refusal names it.
/// Why:
///  A mismatch report must say which field moved,
///  and a closed set keeps the words from drifting between the record,
///  the handler and the wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedFolderField = 'device' | 'inode' | 'birth' | 'owner' | 'mode';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StagedFolderField {
    /// The device.
    Device,
    /// The inode.
    Inode,
    /// The birth time.
    Birth,
    /// The owner.
    Owner,
    /// The permission bits.
    Mode,
}

impl StagedFolderField {
    /// The field's word.
    pub fn word(self) -> &'static str {
        return match self {
            StagedFolderField::Device => "device",
            StagedFolderField::Inode => "inode",
            StagedFolderField::Birth => "birth time",
            StagedFolderField::Owner => "owner",
            StagedFolderField::Mode => "mode",
        };
    }
}

/// The birth time from one creation timestamp.
fn birth_time_of(created: std::time::SystemTime) -> Option<(i64, u32)> {
    let since: std::time::Duration = created.duration_since(std::time::UNIX_EPOCH).ok()?;
    return Some((
        i64::try_from(since.as_secs()).unwrap_or(i64::MAX),
        since.subsec_nanos(),
    ));
}

impl StagedFolderIdentity {
    /// Compare an existing cache entry without following a link or walking into a mounted clone.
    /// A report needs the same live identity as cleanup.
    pub(crate) fn observed(
        cache: &std::fs::File,
        guid: crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid,
    ) -> Result<Self, String> {
        let component = super::staging_folder_name::staging_folder_name(guid);
        let folder = match crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_at(cache,std::ffi::OsStr::new(&component)) {
            Ok(folder) => folder,
            Err(error) => return Err(format!("could not inspect {component} without crossing a mount or following a link ({error}). Keep the claim and check the staging mount and cache permissions")),
        };
        return match Self::of(&folder) {
            Ok(identity) => Ok(identity),
            Err(error) => Err(error.message()),
        };
    }

    /// The identity the folder's own descriptor reports.
    ///
    /// # Errors
    /// The descriptor's metadata could not be read.
    pub fn of(folder: &std::fs::File) -> Result<Self, StagedFolderRefusal> {
        let facts: std::fs::Metadata = match folder.metadata() {
            Ok(facts) => facts,
            Err(error) => {
                return Err(StagedFolderRefusal::Unreadable {
                    path: String::from("the staging folder's descriptor"),
                    reason: error.to_string(),
                });
            }
        };
        let birth: Option<(i64, u32)> = facts.created().ok().and_then(birth_time_of);
        return Ok(StagedFolderIdentity {
            device: facts.dev(),
            inode: facts.ino(),
            birth,
            owner: facts.uid(),
            mode: facts.mode() & 0o7777,
        });
    }

    /// Every field in which this identity differs from `recorded`.
    pub fn differences(
        &self,
        recorded: &StagedFolderIdentity,
    ) -> Vec<StagedFolderField> {
        let mut fields: Vec<StagedFolderField> = Vec::new();
        if self.device != recorded.device {
            fields.push(StagedFolderField::Device);
        }
        if self.inode != recorded.inode {
            fields.push(StagedFolderField::Inode);
        }
        // A record that holds no birth time did not record the field, so it compares nothing there. A record that
        // holds one compares it strictly.
        if recorded.birth.is_some() && self.birth != recorded.birth {
            fields.push(StagedFolderField::Birth);
        }
        if self.owner != recorded.owner {
            fields.push(StagedFolderField::Owner);
        }
        if self.mode != recorded.mode {
            fields.push(StagedFolderField::Mode);
        }
        return fields;
    }

    /// What:
    ///  The same five fields read from the slot identity the store records.
    /// Why:
    ///  A reattach compares the slot folder's identity,
    ///  and the store keeps device,
    ///  inode,
    ///  owner and mode plus both ACLs but no birth time,
    ///  so the field the store does not hold is left unrecorded rather than guessed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const identity = StagedFolderIdentity.fromCloneFolder(recorded);
    /// ```
    pub fn from_clone_folder(
        recorded: &crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::CloneFolderIdentity
    ) -> Self {
        return StagedFolderIdentity {
            device: recorded.device,
            inode: recorded.inode,
            birth: None,
            owner: recorded.owner,
            mode: recorded.mode & 0o7777,
        };
    }

    /// The fields as one phrase,
    /// for a refusal that must name more than one.
    pub fn field_names(fields: &[StagedFolderField]) -> String {
        let mut words: Vec<&str> = Vec::with_capacity(fields.len());
        for field in fields {
            words.push(field.word());
        }
        return words.join(", ");
    }

    /// The identity in words,
    /// for a report that must say what it read.
    pub fn describe(&self) -> String {
        let birth: String = match self.birth {
            Some((seconds, nanos)) => format!("{seconds}.{nanos:09}"),
            None => String::from("not reported"),
        };
        return format!(
            "device {}, inode {}, birth {}, owner {}, mode {:04o}",
            self.device, self.inode, birth, self.owner, self.mode
        );
    }
}

/// The identity includes birth time when available.
/// A device change is a refusal here even if the inode number happens to agree.
pub(super) fn check_identity(
    folder: &File,
    expected: &StagedFolderIdentity,
    name: &str,
) -> Result<(), String> {
    let found =
        StagedFolderIdentity::of(folder).map_err(StagedFolderRefusal::into_message)?;
    if &found != expected {
        return Err(format!(
            "the folder {name} differs from its staging claim. Keep both and inspect the interrupted removal"
        ));
    }
    return Ok(());
}


/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "staged_folder_identity_tests.rs"]
mod tests;
