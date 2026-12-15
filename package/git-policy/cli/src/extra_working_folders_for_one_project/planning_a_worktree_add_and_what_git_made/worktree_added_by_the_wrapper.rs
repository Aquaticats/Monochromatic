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
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::{
    RegistrationRefusal,
    read_record_here,
    registration_of,
};
#[cfg(target_os = "linux")]
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// Tag used for diagnostics from this module.
const TAG: &str = "worktreeAddedByTheWrapper";

/// The name of the record inside a worktree's administrative directory.
/// Why the name carries the program:
///  the directory belongs to Git,
///  and a person reading it should know which program put the file there.
pub const ADDED_RECORD_NAME: &str = "monochromatic-git-policy-cli-worktree-added";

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
    let admin: PathBuf =
        registration_of(common_dir, worktree).map_err(RegistrationRefusal::into_words)?;
    let mut bytes: Vec<u8> = worktree.as_os_str().as_bytes().to_vec();
    bytes.push(b'\n');
    return write_creation(&admin, &bytes);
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
///  The same record written for `worktree`,
/// with a failure only logged,
/// for a caller whose command has already succeeded.
/// Why:
///   A worktree that Git accepted is the person's worktree whatever the record says;
///  a record that cannot be written costs the automatic cleanup of that one worktree and nothing else,
///  and must not make a successful `git worktree add` fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordOrLog(commonDir, worktree) // never throws
/// ```
pub fn record_or_log(
    common_dir: &Path,
    worktree: &Path,
) {
    let Err(reason) = record(common_dir, worktree) else {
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
    return read_creation(admin).is_some_and(|bytes| {
        return without_the_terminator(&bytes) == worktree.as_os_str().as_bytes();
    });
}

/// Read a bounded,
/// regular creation record without accepting a link.
fn read_creation(admin: &Path) -> Option<Vec<u8>> {
    return read_record_here(
        &admin.join(ADDED_RECORD_NAME),
        "the record that says the wrapper made this worktree",
    )
    .ok();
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
#[derive(Debug, Eq, PartialEq)]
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

/// The same digest names a fresh clone in the registration and in the service queue.
#[cfg(target_os = "linux")]
pub(crate) fn clone_digest(binding: &BindingRecord) -> String {
    use crate::waits_logs_names_and_checksums_used_everywhere::sha_1_and_sha_256_of_bytes::sha_1_and_sha_256::sha256;
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::bytes_as_hexadecimal;
    return bytes_as_hexadecimal(&sha256(&binding.encode()));
}

/// What:
///  A fixed length record of the complete,
///  canonical binding,
///  including this add's nonce.
/// Why:
///  The binding covers the paths,
///  directory identities,
///  claim and ZFS identities.
///  The prefix cannot begin an absolute pathname,
///  so old wrappers keep these registrations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const marker = 'zfs-clone-v1 ' + sha256(binding.encode()).toString('hex') + '\n'
/// ```
#[cfg(target_os = "linux")]
fn clone_marker(binding: &BindingRecord) -> Vec<u8> {
    return format!("zfs-clone-v1 {}\n", clone_digest(binding)).into_bytes();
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
    return write_creation(&admin, &clone_marker(binding));
}

/// What:
///  Check the exact registration and managed lock independently of the path in the marker.
/// Why:
///  A copied registration,
///  a personal lock and even a shortened managed lock must keep the clone.
///  The removal also has to prove the live ZFS identities before it can unmount anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return binding.isFilledFor(common, admin, slot) && lock.equals(lockBytes(binding.nonce))
/// ```
#[cfg(target_os = "linux")]
fn this_clone(
    common: &Path,
    admin: &Path,
    slot: &Path,
    binding: &BindingRecord,
) -> bool {
    use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
        binding_encoding::FolderIdentity,
        binding_words::Phase,
        lock_and_pointer_readings::read_the_lock,
        lock_words::lock_file_bytes,
        reading_a_bounded_file::Reading,
    };
    return binding.phase == Phase::Filled
        && binding.slot_path().as_deref() == Some(slot)
        && binding.repository_path().as_deref() == Some(common)
        && binding.registration_path().as_deref() == Some(admin)
        && FolderIdentity::of_folder(common).ok() == Some(binding.repository_identity)
        && binding.registration_identity.is_some()
        && FolderIdentity::of_folder(admin).ok() == binding.registration_identity
        && read_the_lock(admin) == Reading::Bytes(lock_file_bytes(&binding.nonce));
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
    if without_the_terminator(&bytes) == worktree.as_os_str().as_bytes() {
        return Some(Creation::Ordinary);
    }
    #[cfg(target_os = "linux")]
    {
        use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
            registration_home::{home_folder, slot_of},
            slot_state_readings::{BindingReading, read_binding_reading},
        };
        let slot = slot_of(worktree).ok()?;
        if let BindingReading::Record(binding) = read_binding_reading(&home_folder(common), &slot)
            && bytes == clone_marker(&binding)
            && this_clone(common, admin, worktree, &binding)
        {
            return Some(Creation::Clone(binding));
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _unused = common;
    return None;
}

/// The records of the worktrees a wrapper made stay out of the release executable's tests.
#[cfg(test)]
#[path = "worktree_added_by_the_wrapper_tests.rs"]
mod tests;
