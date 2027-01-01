//! What:
//!  The reads the staging calls make of this process's mount table,
//!  mount namespace and boot identity.
//! Why:
//!  The kernel's own calls delegate to these reads,
//!  so `staging_calls.rs` stays within the package's line limit and the reads are named in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const table = tableOf(calls);
//! const facts = mountFactsOf(calls, mountId);
//! ```

/// The process's mount table path and its mount facts.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MOUNTINFO_PATH,
    MountFacts,
    read_staging_mounts,
};
/// The call names a refusal carries.
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall;
/// The trait every staging call and its control keeps.
use super::staging_call_words::refused;
use super::staging_calls_the_handles::{
    BOOT_ID_PATH,
    mount_namespace_pair,
};

/// What:
///  One mount's facts from this process's table.
/// Why:
///  A call that names a mount reads its facts here,
///  and a missing mount is a refusal with its errno.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mountFactsOf(calls, mountId);
/// ```
pub(super) fn mount_facts_of(
    mount_id: u64
) -> Result<MountFacts, super::staging_call_words::StagingCallRefusal> {
    let table: Vec<MountFacts> = mount_table_of()?;
    for facts in table {
        if facts.mount_id == mount_id {
            return Ok(facts);
        }
    }
    return Err(super::staging_call_words::StagingCallRefusal {
        call: StagingCall::MountTable,
        errno: libc::ENOENT,
        detail: format!("mount {mount_id} is not on this process's table at {MOUNTINFO_PATH}"),
    });
}

/// What:
///  This process's whole mount table.
/// Why:
///  Every mount read of the route goes through one read of MOUNTINFO_PATH.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mountTableOf(calls);
/// ```
pub(super) fn mount_table_of()
-> Result<Vec<MountFacts>, super::staging_call_words::StagingCallRefusal> {
    return match read_staging_mounts(std::path::Path::new(MOUNTINFO_PATH)) {
        Ok(table) => Ok(table),
        Err(error) => Err(refused(StagingCall::MountTable, error)),
    };
}

/// What:
///  This process's mount namespace device and inode.
/// Why:
///  A bind records its mount namespace in the staged folder's identity,
///  and the pair is read from /proc.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespacePairOf(calls);
/// ```
pub(super) fn namespace_pair_of()
-> Result<(u64, u64), super::staging_call_words::StagingCallRefusal> {
    return match mount_namespace_pair() {
        Ok(pair) => Ok(pair),
        Err(error) => Err(refused(StagingCall::Namespace, error)),
    };
}

/// What:
///  This boot's identifier.
/// Why:
///  A staged record names the boot that made it,
///  and a different boot cannot reopen its file handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bootOf(calls);
/// ```
pub(super) fn boot_of() -> Result<String, super::staging_call_words::StagingCallRefusal> {
    let text: String = match std::fs::read_to_string(BOOT_ID_PATH) {
        Ok(text) => text,
        Err(error) => return Err(refused(StagingCall::Boot, error)),
    };
    return Ok(String::from(text.trim()));
}
