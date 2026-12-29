//! What:
//!  The one record that says the wrapper made a linked worktree,
//!  and the reading of it.
//! Why:
//!  The wrapper removes a worktree by itself only when it can prove it made that worktree.
//!  `git worktree remove` deletes every file Git ignores,
//!  and a person's own worktree can hold ignored work of theirs
//!  (a `.env`,
//!  a database dump,
//!  a folder of notes),
//!  so guessing "the wrapper made it" from a subvolume root or from the path would discard their data.
//!  Nothing else on disk proves it today:
//!  a registration writes its copy owner only when Git refused an existing destination
//!  (`worktree_add_binding.rs`),
//!  and the ignored-state copy removes its journal when the copy finishes.
//!  The ordinary add writes this record,
//!  one small file beside the registration,
//!  and every automatic removal asks for it first.
//!  A fresh ZFS clone instead records its binding digest under the same name while the add owns the slot.
//!  An older or resumed clone keeps its separate dataset and binding records and needs manual removal.
//!  Which registration that is,
//! and that it is this repository's worktree at this path,
//!  is proved by `worktree_registration_proof.rs`.
//!  The registration's directory is deleted with the worktree,
//!  so the record needs no removal of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! recordAddedByTheWrapper(commonDir, worktree);          // after a `git worktree add` that git accepted
//! addedByTheWrapper(admin, worktree)                     // false when no record, or one naming another path
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_private_file_unsynced;
use crate::waits_logs_names_and_checksums_used_everywhere::reading_the_pathnames_git_prints_and_the_hook_paths_it_configures::hooks_path_values::without_the_terminator;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::registration_of;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::clear_swept_mark;
#[cfg(target_os = "linux")]
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
    binding_record::BindingRecord,
    clone_creation_proof::{
        clone_digest,
        clone_marker,
        proved_clone,
        this_clone,
    },
};
use crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::{
    RegistrationRefusal,
    read_creation,
};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    SystemTime,
    UNIX_EPOCH,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeAddedByTheWrapper";

/// The name of the record inside a worktree's administrative directory.
/// Why the name carries the program:
///  the directory belongs to Git,
///  and a person reading it should know which program put the file there.
pub const ADDED_RECORD_NAME: &str = crate::linux_file_and_disk_calls::reading_where_a_worktree_and_its_registration_point::worktree_registration_record::ADDED_RECORD_NAME;

/// What:
///  The reason a merge and its service give when the registration cannot prove this wrapper created that path.
/// Why:
///  A missing record,
///  one that cannot be read and one naming a different path all give the same answer.
///  A ZFS clone can also have its own identity record without this proof.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unverifiedCreation = "the wrapper could not verify its creation record for this path …"
/// ```
pub(crate) const UNVERIFIED_CREATION: &str = "the wrapper could not verify its creation record for this path in Git's worktree registration. Files ignored by Git may be yours";

/// What:
///  Write the record that this repository's wrapper made the worktree at `worktree`.
/// Why:
///   The add that made the worktree calls this once real Git accepted it;
///  a record of the path is what a later automatic removal compares against,
///  so a registration that a later command replaced at another path is not taken for this one.
///  The write is not flushed:
///  a record a power loss takes back only keeps a worktree that nobody then removes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordAddedByTheWrapper(commonDir, worktree); // throws the reason
/// ```
pub fn record(
    common_dir: &Path,
    worktree: &Path,
) -> Result<(), String> {
    return record_with(common_dir, worktree, None);
}

/// What:
///  Write the record that this repository's wrapper made the worktree at `worktree`,
///  with `started` as the moment the add began.
/// Why:
///  The sweep compares an ignored file's modification time with the add's start,
///  so a file written during the add keeps the worktree while a copied source file's older time does not.
///  The start is stored in the record beside the path,
///  separated by NUL bytes the path cannot hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordWhenStarted(commonDir, worktree, started); // throws the reason
/// ```
pub(crate) fn record_when_started(
    common_dir: &Path,
    worktree: &Path,
    started: SystemTime,
) -> Result<(), String> {
    return record_with(common_dir, worktree, Some(started));
}

/// What:
///  Write the record with the add's start,
///  or with the path alone when nobody knows the start.
/// Why:
///  A start that is only guessed would call a file written during the add older than it,
///  so a caller without one leaves the record as it was before the start was kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordWith(commonDir, worktree, started); // throws the reason
/// ```
fn record_with(
    common_dir: &Path,
    worktree: &Path,
    started: Option<SystemTime>,
) -> Result<(), String> {
    let admin: PathBuf =
        registration_of(common_dir, worktree).map_err(RegistrationRefusal::into_words)?;
    let bytes: Vec<u8> = ordinary_record_bytes(worktree, started);
    write_creation(&admin, &bytes)?;
    clear_the_slots_swept_mark(common_dir, worktree);
    return Ok(());
}

/// What:
///  The bytes of an ordinary add's record:
///  the worktree's path,
///  and the add's start after two NUL bytes when one is given.
/// Why:
///  A path holds no NUL byte,
///  so a reader tells this record from a version in use's path-only record by the first NUL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = [pathBytes, ...(started ? [0, seconds, 0, nanoseconds] : []), 10];
/// ```
fn ordinary_record_bytes(
    worktree: &Path,
    started: Option<SystemTime>,
) -> Vec<u8> {
    let mut bytes: Vec<u8> = worktree.as_os_str().as_bytes().to_vec();
    if let Some(moment) = started {
        let since: std::time::Duration = moment.duration_since(UNIX_EPOCH).unwrap_or_default();
        bytes.push(0);
        bytes.extend_from_slice(since.as_secs().to_string().as_bytes());
        bytes.push(0);
        bytes.extend_from_slice(since.subsec_nanos().to_string().as_bytes());
    }
    bytes.push(b'\n');
    return bytes;
}

/// Whether a record byte is the NUL separator between a path and its start fields.
fn a_nul_byte(byte: &u8) -> bool {
    return *byte == 0;
}

/// What:
///  The worktree path and optional start in an ordinary add's record bytes,
///  or nothing when the record is damaged.
/// Why:
///  A path-only record of the version in use has no start and is read as that version read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parsed = ordinaryRecordOf(bytes); // { path, started? } | undefined
/// ```
fn ordinary_record_of(bytes: &[u8]) -> Option<(Vec<u8>, Option<(i64, u32)>)> {
    let body: &[u8] = without_the_terminator(bytes);
    let Some(at) = body.iter().position(a_nul_byte) else {
        return Some((body.to_vec(), None));
    };
    let path: &[u8] = &body[..at];
    let rest: &[u8] = &body[at + 1..];
    let mut fields = rest.split(a_nul_byte);
    let second_field: &[u8] = fields.next()?;
    let nanosecond_field: &[u8] = fields.next()?;
    if fields.next().is_some() {
        return None;
    }
    let second: i64 = std::str::from_utf8(second_field).ok()?.parse().ok()?;
    let nanosecond: u32 = std::str::from_utf8(nanosecond_field).ok()?.parse().ok()?;
    return Some((path.to_vec(), Some((second, nanosecond))));
}

/// Clears the old swept mark after the worktree's record is written,
/// logging a mark that cannot be removed without failing the record.
pub(crate) fn clear_the_slots_swept_mark(
    common_dir: &Path,
    worktree: &Path,
) {
    let Err(reason) = clear_swept_mark(common_dir, worktree) else {
        return;
    };
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(TAG, reason.as_str());
}

/// Write either format at the same name so an ordinary add can never shadow the clone marker.
fn write_creation(
    admin: &Path,
    bytes: &[u8],
) -> Result<(), String> {
    let record_path: PathBuf = admin.join(ADDED_RECORD_NAME);
    return match write_private_file_unsynced(record_path.as_path(), bytes) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "the record {} cannot be written ({error})",
            record_path.display()
        )),
    };
}

/// What:
///  The same record written for `worktree` with `started` as the add's start,
///  with a failure only logged.
/// Why:
///  A worktree that Git accepted is the person's worktree whatever the record says;
///  a record that cannot be written costs the automatic cleanup of that one worktree and nothing else,
///  and must not make a successful `git worktree add` fail.
///  The forwarded add knows when it began and passes that moment here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordOrLogWhenStarted(commonDir, worktree, started) // never throws
/// ```
pub(crate) fn record_or_log_when_started(
    common_dir: &Path,
    worktree: &Path,
    started: SystemTime,
) {
    let Err(reason) = record_when_started(common_dir, worktree, started) else {
        return;
    };
    crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn(TAG, format!("this worktree is not recorded as one the wrapper made, so no later command removes it by itself: {reason}").as_str());
}

/// What:
///  Whether the record beside the registration `admin` says this wrapper made the worktree at `worktree`.
/// Why:
///  This reader recognizes ordinary adds only.
///  A managed clone needs its own proof.
///  A record that cannot be read,
///  is empty,
///  or names another path is not this worktree's,
///  and is a "no" like an absent one.
///  The record ends with the one line feed `record` writes,
///  and the path before it is compared as bytes,
///  so a worktree whose path ends in a space is the worktree the record names.
///  The record is read without waiting for a writer,
///  so a named pipe planted at its name cannot hold a removal
///  (`SPEC.md`,
///  "Every wait has a bound").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// addedByTheWrapper(admin, worktree) // boolean
/// ```
pub fn added_by_the_wrapper(
    admin: &Path,
    worktree: &Path,
) -> bool {
    let Some(bytes) = read_creation(admin) else {
        return false;
    };
    let Some((path, _started)) = ordinary_record_of(&bytes) else {
        return false;
    };
    return path.as_slice() == worktree.as_os_str().as_bytes();
}

/// What:
///  The moment the ordinary add that wrote the record began,
///  or nothing for a path-only record of an earlier release or one that names another worktree.
/// Why:
///  A file whose modification time is not older than the add's start keeps the worktree,
///  while a path-only record is judged as the earlier version judged it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const started = startedOfTheAdd(admin, worktree); // [seconds, nanoseconds] | undefined
/// ```
pub(crate) fn started_of_the_add(
    admin: &Path,
    worktree: &Path,
) -> Option<(i64, u32)> {
    let bytes: Vec<u8> = read_creation(admin)?;
    let (path, started): (Vec<u8>, Option<(i64, u32)>) = ordinary_record_of(&bytes)?;
    if path.as_slice() != worktree.as_os_str().as_bytes() {
        return None;
    }
    return started;
}

/// What:
///  The evidence a merge found beside the registration.
/// Why:
///  Only a path record may lead to Git's ordinary removal.
///  A clone has to prove this exact add again under its slot claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Creation = { kind: 'ordinary' } | { kind: 'clone', binding: BindingRecord }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum Creation {
    /// A path recorded by the ordinary add.
    Ordinary,
    /// A fresh,
    /// finished clone whose exact lock was still in place.
    #[cfg(target_os = "linux")]
    Clone(Box<BindingRecord>),
}

impl Creation {
    /// What:
    ///  Check the type of the request and,
    ///  for a clone,
    ///  the entire binding the merge authorized.
    /// Why:
    ///  A replacement can have its own current identity file beside the registration.
    ///  Only the queued key survives independently of that folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return ordinary ? key.length === sha1Digits : key === cloneDigest(binding)
    /// ```
    pub(crate) fn matches_request(
        &self,
        key: &str,
    ) -> bool {
        use crate::reading_what_a_commit_would_save::reading_the_bytes_a_commit_would_save::object_names_and_modes::SHA1_HEX_LENGTH;
        return match self {
            Self::Ordinary => key.len() == SHA1_HEX_LENGTH,
            #[cfg(target_os = "linux")]
            Self::Clone(binding) => key == clone_digest(binding),
        };
    }
}

/// What:
///  Bind a new clone's Git registration to the completed add while that add owns the slot.
/// Why:
///  A resumed or older add has no evidence that the original creation followed this rule.
///  Missing evidence leaves the clone for a person to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeCreation(registrationOf(common, slot), cloneMarker(binding))
/// ```
#[cfg(target_os = "linux")]
pub(crate) fn record_clone(
    common: &Path,
    slot: &Path,
    binding: &BindingRecord,
) -> Result<(), String> {
    let admin = registration_of(common, slot).map_err(RegistrationRefusal::into_words)?;
    if !this_clone(common, &admin, slot, binding) {
        return Err(String::from(
            "the completed add, registration and managed lock do not agree",
        ));
    }
    write_creation(&admin, &clone_marker(binding))?;
    clear_the_slots_swept_mark(common, slot);
    return Ok(());
}

/// What:
///  Accept a path record or an exact match to a completed clone add.
/// Why:
///  Looking only at the lock would also admit old clones.
///  The common directory is supplied by the verified registration,
///  independently of the binding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const evidence = creationForRemoval(common, admin, worktree)
/// ```
pub(crate) fn creation_for_removal(
    common: &Path,
    admin: &Path,
    worktree: &Path,
) -> Option<Creation> {
    let bytes = read_creation(admin)?;
    if let Some((path, _started)) = ordinary_record_of(&bytes)
        && path.as_slice() == worktree.as_os_str().as_bytes()
    {
        return Some(Creation::Ordinary);
    }
    #[cfg(target_os = "linux")]
    return proved_clone(common, admin, worktree, &bytes).map(Creation::Clone);
    #[cfg(not(target_os = "linux"))]
    {
        let _unused = common;
        return None;
    }
}

/// The records of the worktrees a wrapper made stay out of the release executable's tests.
#[cfg(test)]
#[path = "worktree_added_by_the_wrapper_tests.rs"]
mod tests;
