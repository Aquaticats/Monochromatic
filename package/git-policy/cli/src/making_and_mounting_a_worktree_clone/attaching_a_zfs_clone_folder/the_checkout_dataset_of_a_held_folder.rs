//! What:
//!  Tie the worktrees folder and each uncovered slot to the checkout's mounted ZFS dataset.
//! Why:
//!  An inode can recur on another dataset.
//!  The kernel can assign another device number to the very same dataset on the next boot.
//!  Read the source of the mount pinned by the open checkout,
//!  then ask OpenZFS for that dataset's permanent identifier.
//!  The mount number is only for live comparisons.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const parentIdentity = captureParent(checkout, parent, canonical);
//! const slotIdentity = captureSlot(parent, parentIdentity, slot);
//! ```

use super::attach_the_clones_words::ZFS_FILE_SYSTEM_TYPE;
use super::attached_mount_identity::mount_facts_of;
use super::clone_folder_identity::CloneFolderIdentity;
use super::clone_slot_walk_names::WORKTREES_PARENT_NAMES;
use super::clone_slot_walk_refusals::{WalkRefusal, WalkRefusalReason};
use super::installed_root_copy_version::{
    ROOT_COPY_PATH,
    old_root_copy_line,
    shared_checkout_sentence,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::{
    mount_id_of,
    observed_path,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;
use std::fs::File;
use std::io::{Error, Result};
use std::num::NonZeroU64;
use std::path::Path;

/// A shared peer group in the kernel's mount table.
const SHARED: &str = "shared:";
/// A mount the kernel forbids binding elsewhere.
const UNBINDABLE: &str = "unbindable";

/// What:
///  Require the whole checkout at its canonical path on a shared ZFS mount.
/// Why:
///  A bind of a subtree exposes other folders under the same dataset GUID.
///  A checkout on another filesystem keeps the original comparison of device numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const source = sourceOfCheckout(mount, canonical);
/// ```
fn source_of_checkout<'mount>(
    mount: &'mount MountFacts,
    canonical: &Path,
    old_root_version_line: Option<&str>,
) -> Result<Option<&'mount str>> {
    if mount.filesystem_type != ZFS_FILE_SYSTEM_TYPE || mount.mount_point != canonical {
        return Ok(None);
    }
    if mount.root != Path::new("/")
        || mount.optional_field(SHARED).is_none()
        || mount.optional_field(UNBINDABLE).is_some()
    {
        return Err(Error::other(shared_checkout_sentence(
            mount,
            canonical,
            old_root_version_line,
        )));
    }
    return Ok(Some(mount.source.as_str()));
}

/// What:
///  The installed root copy's version line when this mount is the checkout an old copy leaves.
/// Why:
///  Only a root copy proved older earns the changeover sentence,
///  and a shared or unbindable mount never reaches the refusal that names it.
fn old_root_copy_of(mount: &MountFacts) -> Option<String> {
    if mount.filesystem_type != ZFS_FILE_SYSTEM_TYPE
        || mount.optional_field(SHARED).is_some()
        || mount.optional_field(UNBINDABLE).is_some()
        || mount.root != Path::new("/")
    {
        return None;
    }
    return old_root_copy_line(Path::new(ROOT_COPY_PATH));
}

/// What:
///  Read the permanent GUID of the file system the kernel names as this mount's source.
/// Why:
///  A missing GUID or a failed read cannot turn a ZFS observation into an unbound record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guid = checkoutGuid(source);
/// ```
fn checkout_guid(source: &str) -> Result<NonZeroU64> {
    let device = ZfsDevice::open().map_err(Error::other)?;
    let dataset = match device.objset_stats(source) {
        Ok(dataset) => dataset,
        Err(error) => {
            return Err(Error::other(format!(
                "could not read the checkout dataset GUID for `{source}` ({error}). Check the mounted source and access to OpenZFS before retrying."
            )));
        }
    };
    if dataset.stats.dds_is_snapshot != 0 || dataset.stats.dds_inconsistent != 0 {
        return Err(Error::other(format!(
            "the checkout mount names a snapshot or inconsistent dataset `{source}`. Check the mounted source before retrying."
        )));
    }
    let Some(guid) = NonZeroU64::new(dataset.stats.dds_guid) else {
        return Err(Error::other(format!(
            "OpenZFS returned no dataset GUID for `{source}`. Check the mounted checkout and its dataset before retrying."
        )));
    };
    return Ok(guid);
}

/// What:
///  Capture the parent and bind it to the open checkout's live mount.
/// Why:
///  Both descriptors come from the walk that refuses links and mount crossings.
///  Read the mount by its number so a covering mount cannot supply the dataset name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = captureParent(checkout, parent, canonical);
/// ```
pub(super) fn capture_parent(
    checkout: &File,
    parent: &File,
    canonical: &Path,
) -> std::result::Result<CloneFolderIdentity, WalkRefusal> {
    let checkout_guid = match held_checkout_guid(checkout, parent, canonical) {
        Ok(guid) => guid,
        Err(error) => return Err(refused_mount(canonical, &error)),
    };
    let fields = match CloneFolderIdentity::capture(parent) {
        Ok(fields) => fields,
        Err(error) => {
            return Err(WalkRefusal {
                component: WORKTREES_PARENT_NAMES.join("/"),
                reason: WalkRefusalReason::UnreadableFields,
                detail: error.to_string(),
            });
        }
    };
    return Ok(CloneFolderIdentity {
        checkout_guid,
        ..fields
    });
}

/// The mount's facts, with a refused table read turned into the caller's error.
fn mount_facts_or_error(mount_id: u64) -> std::result::Result<MountFacts, Error> {
    return match mount_facts_of(mount_id) {
        Ok(facts) => Ok(facts),
        Err(refusal) => Err(Error::other(refusal.message())),
    };
}

/// What:
///  Keep the mount's refusal separate from an unreadable folder identity.
/// Why:
///  Even a completely readable folder can be on a mount that cannot prove the checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = refusedMount(checkout, error);
/// ```
fn refused_mount(
    canonical: &Path,
    error: &Error,
) -> WalkRefusal {
    return WalkRefusal {
        component: canonical.display().to_string(),
        reason: WalkRefusalReason::UnverifiedCheckoutMount,
        detail: error.to_string(),
    };
}

/// What:
///  Return a GUID only for a whole shared ZFS checkout.
///
/// Why:
///  A non-ZFS folder still uses the device comparison while a failed proof must stop the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guid = heldCheckoutGuid(checkout, parent, canonical);
/// ```
fn held_checkout_guid(
    checkout: &File,
    parent: &File,
    canonical: &Path,
) -> Result<Option<NonZeroU64>> {
    let number = mount_id_of(checkout)?;
    if mount_id_of(parent)? != number || observed_path(checkout)? != canonical {
        return Err(Error::other(format!(
            "the path or mount of {} changed during the folder walk. Check the checkout and the worktrees folder before retrying.",
            canonical.display()
        )));
    }
    let mount = mount_facts_or_error(number)?;
    let old_root_line: Option<String> = old_root_copy_of(&mount);
    let Some(source) = source_of_checkout(&mount, canonical, old_root_line.as_deref())? else {
        return Ok(None);
    };
    let guid = checkout_guid(source)?;
    let fresh = mount_facts_or_error(number)?;
    let fresh_old_line: Option<String> = old_root_copy_of(&fresh);
    if source_of_checkout(&fresh, canonical, fresh_old_line.as_deref())? != Some(source)
        || observed_path(checkout)? != canonical
    {
        return Err(Error::other(format!(
            "the mount of {} changed while verifying the checkout dataset `{source}`. Check the mounted checkout before retrying.",
            canonical.display()
        )));
    }
    return Ok(Some(guid));
}

/// What:
///  Carry the parent's verified dataset to an uncovered slot on that very mount.
/// Why:
///  Even a bind mount on the same device must never inherit the parent's authority.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const identity = captureSlot(parent, parentIdentity, slot);
/// ```
pub(crate) fn capture_slot(
    parent: &File,
    identity: &CloneFolderIdentity,
    slot: &File,
) -> Result<CloneFolderIdentity> {
    if mount_id_of(slot)? != mount_id_of(parent)? {
        return Err(Error::other(
            "the slot is on another mount. Check what is mounted there before inspecting the underlying worktree folder.",
        ));
    }
    return Ok(CloneFolderIdentity {
        checkout_guid: identity.checkout_guid,
        ..CloneFolderIdentity::capture(slot)?
    });
}

/// Controls for the evidence available from the checkout mount.
#[cfg(test)]
#[path = "the_checkout_dataset_of_a_held_folder_tests.rs"]
mod tests;
