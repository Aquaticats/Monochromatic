//! What:
//!  The records a removal writes beside a worktree's registration,
//!  and the question they answer:
//!  which worktree the record was written for.
//! Why:
//!  A record outlives the worktree it names,
//!  and a person may add another worktree at the same path meanwhile
//!  (the README's advice is to remove one by hand and add it again),
//!  so the record cannot name its worktree by path alone.
//!  Check the filesystem,
//!  inode and creation time of both directories.
//!  Writes inside them leave these fields alone.
//!  The second record names the worktree a landed sweep compared this one's ignored files with,
//!  which no command of the merge is there to name any more once the sweep has returned.
//!  Both live inside the registration,
//!  so a removal of the worktree takes them with the directory.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const identity = (target, registration) => `${dev}:${ino(registration)} ${dev}:${ino(target)}`;
//! await recordWhatTheServiceCompares(registration, target, comparedWith);
//! const why = whyThisIsAnotherWorktree(item, target, registration); // string | undefined
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::read_record_here;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The file beside a worktree's registration that names the worktree a landed sweep compared its ignored files with.
///
/// It lives in the registration,
/// so a removal of the worktree takes it with the directory,
/// and a worktree that is kept keeps it for the next reading.
pub const COMPARED_WITH_RECORD_NAME: &str = "monochromatic-git-policy-cli-removal-compared-with";

/// The file beside a worktree's registration that names the worktree and the registration the record was written for.
///
/// It holds the device and the inode of each,
/// which is what tells the worktree the proof was made for from one a person
/// added at the same path while the record waited.
pub const IDENTITY_RECORD_NAME: &str = "monochromatic-git-policy-cli-removal-identity";

/// What:
///  The bytes an earlier release keyed one worktree removal by:
///  its path and the registration's device,
///  inode and status-change time.
/// Why:
///  A record that release queued carries no identity beside its registration,
///  so the service falls back to recomputing this name to tell which worktree the record was written for
///  (`why_this_is_another_worktree`).
///  The status-change time moves when a Git command writes inside the registration,
///  which is why the current hand-over does not key a new record by this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removalKey = (target, registration) => concat(pathBytes(target), statIdentity(stat(registration)));
/// ```
pub(crate) fn removal_key(
    target: &Path,
    registration: &Path,
) -> Vec<u8> {
    let mut key: Vec<u8> = path_bytes(target);
    use std::os::unix::fs::MetadataExt as _;
    if let Ok(found) = std::fs::metadata(registration) {
        key.extend_from_slice(found.dev().to_le_bytes().as_slice());
        key.extend_from_slice(found.ino().to_le_bytes().as_slice());
        key.extend_from_slice(found.ctime().to_le_bytes().as_slice());
        key.extend_from_slice(found.ctime_nsec().to_le_bytes().as_slice());
    }
    return key;
}

/// What:
///  The bytes one worktree removal is keyed by now:
///  its path and the identity the filesystem gives the registration and the worktree root.
/// Why:
///  A record's id is its idempotency key,
///  so two sweeps of one landing must write one record,
///  and two worktrees added one after another at the same path must not share one:
///  a `done` record is never removed,
///  and a second removal keyed by the path alone would be taken for the first
///  and never run.
///  The directory identity is the filesystem or ZFS dataset identifier,
///  the inode and the birth time,
///  which a write inside the registration leaves alone and a new directory at the same path replaces.
///  A Git command run in the worktree writes its index inside the registration,
///  which moves the registration's status-change time but none of those three facts,
///  so the worktree keeps one removal record across commands
///  (`a_second_landing_after_a_git_command_in_the_worktree_is_one_removal`,
///  `two_landings_with_nothing_between_them_are_one_removal`).
///  A directory whose identity cannot be read falls back to the earlier key,
///  so a removal of directories a control never made still gets a name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const removalIdentityKey = (target, registration) => concat(pathBytes(target), b'\0', identityBytes(target, registration));
/// ```
pub(crate) fn removal_identity_key(
    target: &Path,
    registration: &Path,
) -> Vec<u8> {
    let mut key: Vec<u8> = path_bytes(target);
    match identity_standing_there(target, registration) {
        Ok(identity) => {
            key.push(0);
            key.extend_from_slice(identity.as_bytes());
        }
        Err(_unreadable) => {
            return removal_key(target, registration);
        }
    }
    return key;
}

/// What:
///  The name one worktree removal is recorded under,
///  which is also what a service tells the worktree the proof was made for from one added at the same path.
/// Why:
///  A record's id is its idempotency key,
///  and the service recomputes the name it was written under before it destroys anything:
///  a value that differs says a worktree a person added at the same path stands there,
///  and that one was never proven anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = (target, registration) => sha1(removalKey(target, registration)).hex();
/// ```
pub fn removal_named_by(
    target: &Path,
    registration: &Path,
) -> String {
    return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(removal_identity_key(target, registration).as_slice())
            .as_slice(),
    );
}

/// What:
///  The name an earlier release wrote for one worktree removal,
///  from the path and the registration's device,
///  inode and status-change time.
/// Why:
///  A record that release queued without an identity file beside the registration still matches its worktree by this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const earlierNamed = (target, registration) => sha1(removalKey(target, registration)).hex();
/// ```
fn earlier_removal_named_by(
    target: &Path,
    registration: &Path,
) -> String {
    return crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::hexadecimal_of_bytes::hexadecimal_of_bytes(
        crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha1(removal_key(target, registration).as_slice())
            .as_slice(),
    );
}

/// What:
///  Use the filesystem identity of a mounted ZFS dataset and the device on other filesystems.
/// Why:
///  The anonymous device number of a ZFS mount changes across reboots.
///  The filesystem identifier survives,
///  as measured in `doc/decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md`.
///  A reused inode still needs the registration's birth time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = identityOf(openDirectoryWithoutLinks(path))
/// ```
#[cfg(target_os = "linux")]
fn identity_of(path: &Path) -> Result<(String, String), String> {
    use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
    use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
        FilesystemKind,
        classify_magic,
    };
    use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_identity::StagedFolderIdentity;
    let folder = match open_root(path) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the directory {} cannot be opened ({error})",
                path.display()
            ));
        }
    };
    let facts = match StagedFolderIdentity::of(&folder) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the identity of {} cannot be read ({error:?})",
                path.display()
            ));
        }
    };
    let mount = match rustix::fs::fstatfs(&folder) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!(
                "the filesystem of {} cannot be read ({error})",
                path.display()
            ));
        }
    };
    let filesystem = if classify_magic(mount.f_type as u64) == FilesystemKind::Zfs {
        let Some(dataset) = facts.filesystem_id else {
            return Err(format!(
                "the ZFS dataset of {} has no readable identity",
                path.display()
            ));
        };
        format!("zfs-fsid_{dataset}")
    } else {
        facts.device.to_string()
    };
    let Some((seconds, nanos)) = facts.birth else {
        return Err(format!(
            "the creation time of {} cannot be read, so its identity cannot be proven",
            path.display()
        ));
    };
    return Ok((
        format!("{filesystem}:{}:{seconds}:{nanos}", facts.inode),
        format!("{}:{}", facts.device, facts.inode),
    ));
}

/// A system without Linux mount descriptors uses the directory's own device and inode.
/// A missing directory is never a matching identity.
#[cfg(not(target_os = "linux"))]
fn identity_of(path: &Path) -> Result<(String, String), String> {
    use std::os::unix::fs::MetadataExt as _;
    return match std::fs::symlink_metadata(path) {
        Ok(found) if found.is_dir() => {
            let text = format!("{}:{}", found.dev(), found.ino());
            Ok((text.clone(), text))
        }
        Ok(_) => Err(format!("{} is not a directory", path.display())),
        Err(error) => Err(format!("{} cannot be identified ({error})", path.display())),
    };
}

/// What:
///  The two directory identities of the registration and the worktree root.
/// Why:
///  A removal must check both again after waiting for the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = identityOf(registration) + ' ' + identityOf(target)
/// ```
/// # Errors
///
/// The reason either directory cannot be identified.
pub(crate) fn identity_standing_there(
    target: &Path,
    registration: &Path,
) -> Result<String, String> {
    return Ok(read_removal_identity(target, registration)?.current);
}

/// Both spellings come from the same two observations.
/// Only a request already on disk can use the device and inode spelling of an older build.
/// A new retry must compare all the available evidence.
pub(super) struct RemovalIdentity {
    /// Current spelling for every new record.
    pub(super) current: String,
    /// The device and inode of both live directories.
    previous: String,
}

impl RemovalIdentity {
    /// A missing or malformed legacy value never matches these exact bytes.
    pub(super) fn matches(
        &self,
        recorded: &str,
    ) -> bool {
        return recorded == self.current || recorded == self.previous;
    }
}

/// Check an existing queue or interrupted-removal record without rewriting it.
/// Both directories must still be readable.
pub(super) fn read_removal_identity(
    target: &Path,
    registration: &Path,
) -> Result<RemovalIdentity, String> {
    let (admin, previous_admin) = identity_of(registration)?;
    let (root, previous_root) = identity_of(target)?;
    return Ok(RemovalIdentity {
        current: format!("{admin} {root}"),
        previous: format!("{previous_admin} {previous_root}"),
    });
}

/// What:
///  Write what the service will compare before it destroys anything:
///  the identity of the two directories the record is about,
///  and the worktree the sweep compared this one's ignored files with.
/// Why:
///  Both are things the service cannot read for itself:
///  the worktree the proof was made from is named by no command of the merge once it has returned,
///  and the record has no field for either without changing the shape a service of an earlier release parses.
///  They live beside the registration,
///  which the removal deletes,
///  so they need no cleanup of their own,
///  and a file already holding the same bytes is left untouched:
///  a sweep that runs twice writes one record and one of each of these.
///  A hand-over whose writes fail does not happen,
///  and the sweep keeps the worktree with the reason the caller answers,
///  so no record of this release's shape is ever queued without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await recordWhatTheServiceCompares(registration, target, comparedWith);
/// ```
pub(crate) fn record_what_the_service_compares(
    registration: &Path,
    target: &Path,
    compared_with: Option<&Path>,
) -> Result<(), String> {
    write_beside_the_registration(
        registration,
        IDENTITY_RECORD_NAME,
        format!("{}\n", identity_standing_there(target, registration)?).as_bytes(),
    )?;
    if let Some(source) = compared_with {
        write_beside_the_registration(
            registration,
            COMPARED_WITH_RECORD_NAME,
            format!("{}\n", source.display()).as_bytes(),
        )?;
    }
    return Ok(());
}

/// What:
///  Write one record beside a registration,
///  unless it already holds a reading,
///  which then stands.
/// Why:
///  A sweep that runs twice writes the same facts,
///  and a file left as it is costs no write and no change of anything the record is keyed by.
///  Two commands of one repository may hand the removal of one worktree over at once,
///  each having proved the worktree against its own checkout,
///  and the record names the checkout the proof was made from:
///  the second command's write lands on a file the first one published,
///  and a publish is exclusive,
///  so the second one read `File exists (os error 17)`.
///  That refusal threw the whole hand-over away,
///  and the worktree was kept with a reason that names a file rather than the worktree:
///  on 2026-12-08 the wrapper printed exactly that about another round's landed worktree
///  (round `git-policy-cli-four-items-leave-the-merge-and-lock-files-that-the-other-folder-reads-and-two-pairs-end`,
///  its kept `merge-origin-main-2.log`,
///  line 48).
///  The record beside a registration is the worktree's own,
///  so the first command that wrote it decided what the proof is compared with,
///  and a later command keeps that reading rather than replacing it:
///  one worktree has one comparison,
///  and the service that destroys the worktree reads it.
///  Nothing is lost by keeping the first:
///  the command that wrote it proved every ignored file of the worktree against that checkout
///  (`worktree_removal_second_look.rs`,
///  `why_the_worktree_stays`),
///  and a comparison whose checkout has gone since refuses the removal rather than guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeBeside(registration, name, bytes); // the first reading of one worktree stands
/// ```
fn write_beside_the_registration(
    registration: &Path,
    name: &str,
    bytes: &[u8],
) -> Result<(), String> {
    // What:     the file one record is published at, beside the registration.
    // Why:      the registration is the worktree's own directory, and the removal takes both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const record = path.join(registration, name);
    // ```
    let record: PathBuf = registration.join(name);
    // What:     the reading the file already holds, when it holds one.
    // Why:      a record that stands decides what the proof is compared with, and this command may not
    //           replace it with its own checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const standing = readRecordHere(record); // undefined when nothing stands there
    // ```
    match read_record_here(record.as_path(), "a record of what the service compares") {
        // What:     the standing reading, which is this worktree's own: the first one stands.
        // Why:      the same bytes are no write, and another command's reading is the proof that removal
        //           was handed over with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Ok(standing) => { if (standing !== bytes) log(`the first reading of ${record} stands`); return; }
        // ```
        Ok(standing) => {
            if standing != bytes {
                crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                    "worktreeRemovalRecords",
                    format!(
                        "the record {} already holds the reading another command of this repository wrote, and that one stands",
                        record.display()
                    )
                    .as_str(),
                );
            }
            return Ok(());
        }
        // What:     nothing stands there, so this command publishes the first reading, or keeps the one a
        //           command that raced it published in the window between the read and the write.
        // Why:      a publish is exclusive, and `File exists` is the second command of a pair,
        //           whose reading stands exactly as a standing record's does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Err => { try { publishExclusive(record, bytes); } catch (e) { if (e.code !== 'EEXIST') throw e; } }
        // ```
        Err(_nothing_stands_there) => {
            return match write_private_file_unsynced(record.as_path(), bytes) {
                Ok(()) => Ok(()),
                // The other command of the pair published between this one's read and its write, and its reading stands.
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
                Err(error) => Err(format!("{} cannot be written ({error})", record.display())),
            };
        }
    }
}

/// What:
///  The identity the hand-over wrote for this record,
///  or nothing when the record was written by an earlier release.
/// Why:
///   A record with no such file is one this release did not write,
///  and the removal falls back to the name the record was keyed by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recorded = identityRecorded(registration); // string | undefined
/// ```
pub(crate) fn identity_recorded(registration: &Path) -> Option<String> {
    let bytes: Vec<u8> = read_record_here(
        registration.join(IDENTITY_RECORD_NAME).as_path(),
        "the identity a removal recorded for this worktree",
    )
    .ok()?;
    let text: String = String::from_utf8(bytes).ok()?.trim_end().to_owned();
    return (!text.is_empty()).then_some(text);
}

/// What:
///  The worktree a landed sweep compared this one's ignored files with,
///  as the sweep wrote it beside the registration.
/// Why:
///   A registration that holds no such record is one no sweep handed over with this release's shape,
///  and then nothing proves the ignored files are safe to delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = comparedWithOf(registration); // Path | undefined
/// ```
pub(crate) fn compared_with_of(registration: &Path) -> Option<PathBuf> {
    let bytes: Vec<u8> = read_record_here(
        registration.join(COMPARED_WITH_RECORD_NAME).as_path(),
        "the worktree a removal compared this one's ignored files with",
    )
    .ok()?;
    let named: &[u8] = bytes.trim_ascii_end();
    if named.is_empty() {
        return None;
    }
    let path: PathBuf = PathBuf::from(OsStr::from_bytes(named));
    return path.is_absolute().then_some(path);
}

/// What:
///  Why the worktree standing at the record's path is not the one the record was written for,
///  or nothing when it is.
/// Why:
///  A record outlives the worktree it names,
///  and the README's own advice,
///  `git worktree remove` by hand,
///  makes the sequence ordinary:
///  a launcher that restarts a session adds a worktree at the path the earlier run used.
///  The identity the hand-over wrote is compared with the one standing there now,
///  and a record this release did not write falls back to the name it was keyed by,
///  which the release before this one computed from the same path and registration.
///  A record that matches neither proves nothing about the worktree in front of it,
///  and the worktree then stays and is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const why = whyThisIsAnotherWorktree(item, target, registration); // string | undefined
/// ```
pub(crate) fn why_this_is_another_worktree(
    item: &WorkItem,
    target: &Path,
    registration: &Path,
) -> Option<String> {
    if let Some(recorded) = identity_recorded(registration) {
        let standing = match read_removal_identity(target, registration) {
            Ok(standing) => standing,
            Err(reason) => return Some(reason),
        };
        if !standing.matches(&recorded) {
            return Some(format!(
                "the worktree the record was written for is gone, and another one stands at {} now; it was left exactly as it is",
                target.display()
            ));
        }
        return None;
    }
    if removal_named_by(target, registration) == item.oid
        || earlier_removal_named_by(target, registration) == item.oid
    {
        return None;
    }
    return Some(format!(
        "nothing proves the worktree standing at {} is the one this record was written for: the registration standing there carries no identity, and the name the record was keyed by does not match it, so it was left exactly as it is",
        target.display()
    ));
}

/// The bytes of a path,
/// for a control that checks the record names the same place twice.
pub fn path_bytes(path: &Path) -> Vec<u8> {
    return path.as_os_str().as_bytes().to_vec();
}

/// Controls of the records a hand-over writes stay out of the release executable.
#[cfg(test)]
#[path = "worktree_remove_hand_over_records_beside_the_registration_tests.rs"]
mod tests;
