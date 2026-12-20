//! What:
//!  The fields the route records for a staging folder:
//!  device,
//!  filesystem identity,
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
//!  On ZFS the device is the mount's anonymous number,
//!  which a reboot can change,
//!  while the filesystem's own `f_fsid` is the dataset's identity,
//!  and survives the reboot
//!  (`doc/decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const identity = stagedFolderIdentityOf(fd); // { device, filesystemId, inode, birth, owner, mode }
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
/// type StagedFolderIdentity = { device: bigint; filesystemId?: bigint; inode: bigint; birth?: [number, number]; owner: number; mode: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StagedFolderIdentity {
    /// The device the folder is on.
    pub device: u64,
    /// What:
    ///  The filesystem's own identifier,
    ///  Linux's `f_fsid`,
    ///  when the kernel reports a nonzero one.
    ///  Its sibling is the device number,
    ///  which is the mount's anonymous minor on ZFS,
    ///  and changes at a reboot.
    /// Why:
    ///  It keeps a folder on another filesystem refused,
    ///  while letting a reboot renumber the device of the same dataset;
    ///  an earlier release wrote no such field,
    ///  so its claims and records have nothing here.
    /// Gotcha:
    ///  On ZFS this is the dataset's `ds_fsid_guid`,
    ///  which survives a reboot;
    ///  other filesystems may allocate a new `f_fsid` at each mount.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// let filesystemId: bigint | undefined;
    /// ```
    pub filesystem_id: Option<u64>,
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
/// type StagedFolderField = 'device' | 'filesystem id' | 'inode' | 'birth' | 'owner' | 'mode';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StagedFolderField {
    /// The device.
    /// A difference in it alone is the same folder after a reboot,
    /// so `differences` does not return it.
    Device,
    /// The filesystem's own identifier.
    FileSystem,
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
            StagedFolderField::FileSystem => "filesystem id",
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
        // What: `rustix::fs::fstatvfs` returns the filesystem's `statvfs` record for the held descriptor,
        //       and `f_fsid` is that filesystem's own identifier.
        // Why:  On ZFS this is the dataset's identifier, which survives a reboot while `st_dev` can move;
        //       a zero answer is not an identifier and becomes `None`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const filesystemId = statfs(fd).f_fsid || undefined;
        // ```
        let filesystem_id: Option<u64> = match rustix::fs::fstatvfs(folder) {
            Ok(mount_facts) => {
                let number: u64 = mount_facts.f_fsid;
                if number == 0 { None } else { Some(number) }
            }
            Err(_) => None,
        };
        // What: `Some(...)` wraps the live filesystem identifier, and `None` leaves it unrecorded.
        // Why:  The parsed identity now carries all six fields into the claim and the staged record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { device: facts.dev(), filesystemId, inode: facts.ino(), birth, owner: facts.uid(), mode: facts.mode() & 0o7777 };
        // ```
        return Ok(StagedFolderIdentity {
            device: facts.dev(),
            filesystem_id,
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
        // What: compare the filesystem's own identifier when the recorded identity has one.
        // Why:  a device number that moved alone is the same ZFS dataset after a reboot,
        //       while a different or unreadable filesystem identifier cannot prove the recorded folder;
        //       an earlier release wrote no identifier, so its claim is compared by the other fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (recorded.filesystemId !== undefined && self.filesystemId !== recorded.filesystemId) fields.push('filesystem id');
        // ```
        if let Some(recorded_filesystem) = recorded.filesystem_id
            && self.filesystem_id != Some(recorded_filesystem)
        {
            fields.push(StagedFolderField::FileSystem);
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
            // What: the slot's store records no filesystem identifier, so the field stays unrecorded.
            // Why:  the comparison then uses the other fields and never compares an unrecorded one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // filesystemId: undefined,
            // ```
            filesystem_id: None,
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
        let filesystem: String = match self.filesystem_id {
            Some(number) => number.to_string(),
            None => String::from("not reported"),
        };
        return format!(
            "device {}, filesystem-id {}, inode {}, birth {}, owner {}, mode {:04o}",
            self.device, filesystem, self.inode, birth, self.owner, self.mode
        );
    }
}

/// What:
///  The folder's live identity when it is the one the claim describes,
///  or a refusal naming the fields that differ.
/// Why:
///  The live identity lets a caller adopt a device number a reboot changed into the claim it rewrites,
///  while an inode,
///  birth time,
///  owner,
///  mode or filesystem identity that differs still refuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkIdentity(folder: File, expected: Identity, name: string): Identity
/// ```
pub(super) fn check_identity(
    folder: &File,
    expected: &StagedFolderIdentity,
    name: &str,
) -> Result<StagedFolderIdentity, String> {
    let found = StagedFolderIdentity::of(folder).map_err(StagedFolderRefusal::into_message)?;
    let fields: Vec<StagedFolderField> = found.differences(expected);
    if !fields.is_empty() {
        return Err(format!(
            "the folder {name} differs from its staging claim in the {}. Keep both and inspect the interrupted removal",
            StagedFolderIdentity::field_names(fields.as_slice())
        ));
    }
    return Ok(found);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "staged_folder_identity_tests.rs"]
mod tests;
