//! A new ZFS worktree records which completed add created it.
//! The service and the mount retirement reader both check the same binding,
//! paths,
//! identities and lock.

use super::binding_record::BindingRecord;
use std::path::Path;

/// An absolute worktree path cannot begin with this marker.
const CLONE_MARKER_PREFIX: &str = "zfs-clone-v1 ";

/// The same digest names a fresh clone in the registration and in the service queue.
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
pub(crate) fn clone_marker(binding: &BindingRecord) -> Vec<u8> {
    return format!("{CLONE_MARKER_PREFIX}{}\n", clone_digest(binding)).into_bytes();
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
pub(crate) fn this_clone(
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
///  Return the binding proved by a creation record read beside this registration.
/// Why:
///  A completed binding can predate automatic removal.
///  Require the precise marker written for the new clone while the add held the slot claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proof = proveCreation(common, admin, slot, markerBytes)
/// ```
pub(crate) fn proved_clone(
    common: &Path,
    admin: &Path,
    worktree: &Path,
    bytes: &[u8],
) -> Option<Box<BindingRecord>> {
    use super::{
        registration_home::{
            home_folder,
            slot_of,
        },
        slot_state_readings::{
            BindingReading,
            read_binding_reading,
        },
    };

    if !bytes.starts_with(CLONE_MARKER_PREFIX.as_bytes()) {
        return None;
    }
    let slot = slot_of(worktree).ok()?;
    if let BindingReading::Record(binding) = read_binding_reading(&home_folder(common), &slot)
        && bytes == clone_marker(&binding)
        && this_clone(common, admin, worktree, &binding)
    {
        return Some(binding);
    }
    return None;
}
