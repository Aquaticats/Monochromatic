//! What:
//!  The route's pool requests:
//!  the device opened behind the start-time gate,
//!  the identity read,
//!  the snapshot,
//!  the clone,
//!  the origin and the delegations,
//!  and the mount request.
//! Why:
//!  Every call is the binding's own typed request,
//!  and no `zfs` program starts
//!  (`package/zfs/request-to-openzfs-kernel-device`;
//!  `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Binding crate and compatibility").
//!  A refused gate disables every raw request,
//!  and the device is opened once behind it,
//!  so a control hands in the gate's answer instead of this machine's `/dev/zfs`.
//!  `add_zfs_pool_answers.rs` reads what the pool answered and
//!  `add_zfs_inventories.rs` lists what an origin and a clone hold,
//!  so this file is the device and the requests it sends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const device = OpenedDevice.open(); // the gate, then /dev/zfs
//! const origin = device.snapshotTheCheckout(pool, name);
//! const clone = device.cloneTheOrigin(target, origin);
//! ```

use super::add_zfs_pool_answers::{
    ObjectIdentityReading,
    an_earlier_run_of_this_add_took_it,
    guid_of,
    read_identity,
    read_identity_reading,
    read_the_clone,
    refuse_any_element,
};
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::{
    delegation_reply::Grant,
    delegation_reply::grants_of,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::{
    BeforeRequests,
    LiveGate,
    Verdict,
    verdict_line,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::dataset_guid_reads::DatasetGuidReads;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::{
    CloneObjectFacts,
    facts_of as facts_from_the_reply,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::writing_the_requests_a_clone_mount_handler_reads::clone_mount_intent_write::CloneIntentWriter;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_slot_and_owed_properties::clone_slot_property;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    DatasetIdentity,
    NvList,
    ZfsDevice,
};

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::CloneMade;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentity;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::{
    ORIGIN_SNAPSHOT_MOUNT_PROPERTY,
    request_text,
};

/// What:
///  The device the route makes its requests through,
///  opened after the gate.
/// Why:
///  A refused gate disables every raw request,
///  and the refusal names the file or the difference rather than the add.
pub struct OpenedDevice {
    /// The open handle.
    pub device: ZfsDevice,
}

/// What:
///  Where the preflight's device comes from:
///  one call that answers the opened device or the sentence saying why it did not,
///  taken as a value so a control answers it without this machine's `/dev/zfs`.
/// Why:
///  Every host control of the preflight reached the real device and opened it
///  (the alpha.47 release pass's Low 4),
///  and the removal refusal's own controls stopped doing that when the reader became a parameter (`b2ee59cff6`),
///  so this is the same seam for the second raw request the add makes.
///  A build of this crate without the test-only switches reads only the live answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheDeviceOpened { open(): OpenedDevice }  // throws the refusal's sentence
/// ```
pub trait TheDeviceOpened {
    /// Run the start-time gate,
    /// then open the kernel's device,
    /// or answer the sentence saying which of the two refused.
    ///
    /// # Throws
    /// The gate's refusal,
    /// or the device's own.
    fn open(&self) -> Result<OpenedDevice, String>;
}

/// What:
///  The release's own answer to `TheDeviceOpened`:
///  the compatibility gate,
///  then the kernel's device.
/// Why:
///  The route's run hands this in,
///  and a control hands in an answer of its own,
///  so the release opens the device exactly where it always did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLiveDevice: TheDeviceOpened = { open: () => OpenedDevice.open() };
/// ```
pub struct TheLiveDevice;

impl TheDeviceOpened for TheLiveDevice {
    fn open(&self) -> Result<OpenedDevice, String> {
        return OpenedDevice::open();
    }
}

impl OpenedDevice {
    /// Run the start-time gate,
    /// then open the kernel's device.
    ///
    /// # Errors
    /// The gate refused,
    /// or the device cannot be opened.
    pub fn open() -> Result<OpenedDevice, String> {
        let verdict: Verdict = LiveGate.verdict();
        if let Verdict::Refused(_refusal) = &verdict {
            return Err(format!(
                "the ZFS compatibility gate refused before any pool request: {}. Ways forward: read what the gate refused above, fix it on the machine that holds the pool, and run the command again",
                verdict_line(&verdict)
            ));
        }
        let device: ZfsDevice = match ZfsDevice::open() {
            Ok(device) => device,
            Err(error) => {
                return Err(format!(
                    "the kernel's ZFS device cannot be opened ({error}), so the clone route cannot serve this add"
                ));
            }
        };
        return Ok(OpenedDevice {
            device,
        });
    }

    /// The persistent GUID of the storage pool that holds both datasets.
    ///
    /// # Errors
    /// The pool properties could not be read or did not include a valid GUID.
    pub(super) fn pool_guid(
        &self,
        name: &str,
    ) -> Result<DatasetGuid, String> {
        let value: u64 = match self.device.pool_guid(name) {
            Ok(value) => value,
            Err(error) => {
                return Err(format!(
                    "the storage pool {name} did not answer with its GUID ({error})"
                ));
            }
        };
        return guid_of(value, name);
    }

    /// One dataset's or snapshot's identity,
    /// read back from the pool.
    ///
    /// # Errors
    /// The object does not answer,
    /// or its statistics carry no GUID.
    pub fn identity_of(
        &self,
        name: &str,
    ) -> Result<ObjectIdentity, String> {
        return read_identity(&self.device, name);
    }

    /// What:
    ///  Read one object's identity,
    ///  answering presence,
    ///  `ENOENT` absence by the kernel's error number,
    ///  or another refusal.
    /// Why:
    ///  A caller below the phase that proves an object treats absence as "not made yet",
    ///  and the object's name in a refusal message must never make that decision.
    pub(crate) fn identity_reading(
        &self,
        name: &str,
    ) -> ObjectIdentityReading {
        return read_identity_reading(&self.device, name);
    }

    /// Take the origin snapshot of the checkout and read its identity back,
    /// or read back the one an earlier run of this add took and never recorded.
    ///
    /// `the_capture_stood` says the frozen capture was published before this run began.
    ///
    /// # Errors
    /// The kernel refused the write or reported a per-name failure,
    /// or the snapshot does not answer afterwards.
    pub fn snapshot_the_checkout(
        &self,
        pool: &str,
        snapshot: &str,
        the_capture_stood: bool,
    ) -> Result<ObjectIdentity, String> {
        match self.device.snapshot(pool, &[snapshot], None) {
            Ok(reply) => refuse_any_element(reply.as_ref(), "the snapshot")?,
            Err(error) if an_earlier_run_of_this_add_took_it(error.errno(), the_capture_stood) => {}
            Err(error) => {
                return Err(format!(
                    "the snapshot {snapshot} was refused ({error}); the pool may be full, and the claim, the slot and the registration stand"
                ));
            }
        }
        return read_identity(&self.device, snapshot);
    }

    /// One dataset's properties as the kernel's reply for it carries them.
    ///
    /// # Errors
    /// The dataset does not answer the pool.
    pub fn facts_of(
        &self,
        name: &str,
    ) -> Result<CloneObjectFacts, String> {
        let identity: DatasetIdentity = match self.device.objset_stats(name) {
            Ok(identity) => identity,
            Err(error) => {
                return Err(format!("{name} does not answer the pool ({error})"));
            }
        };
        return Ok(facts_from_the_reply(name, &identity));
    }

    /// Clone the origin snapshot,
    /// read the clone's identity back,
    /// and keep the properties that reply carries.
    ///
    /// # Errors
    /// The kernel refused the write or reported a per-name failure,
    /// or the clone does not answer afterwards.
    pub fn clone_the_origin(
        &self,
        target: &str,
        origin: &str,
    ) -> Result<CloneMade, String> {
        // No property is sent with the request. A clone inherits its parent's
        // `mountpoint`, which is the clone container and not the origin
        // (`doc/planning/cli-git-zfs-clone-mountpoint-without-the-forbidden-grant.md`,
        // "Where a clone's properties actually come from"), and the accepted
        // design keeps the container at `mountpoint=legacy`
        // (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
        // "Dataset and path layout"). Sending `mountpoint` needs a delegation
        // the design forbids this account, so the request it carries is refused
        // (`doc/decision/cli-git-zfs-clone-inherits-legacy-from-the-container.md`).
        let reply: Option<NvList> = match self.device.clone(target, origin, None) {
            Ok(reply) => reply,
            Err(error) => {
                return Err(format!(
                    "the clone {target} was refused ({error}); the pool may be full, and the origin snapshot's identity is recorded"
                ));
            }
        };
        refuse_any_element(reply.as_ref(), "the clone")?;
        return read_the_clone(&self.device, target);
    }

    /// Write the slot property on one clone so the root sweep derives the
    /// worktree slot from the property when the dataset name is suffixed.
    ///
    /// # Errors
    /// The kernel refused the write or the device cannot be used.
    pub(crate) fn set_clone_slot(
        &self,
        clone: &str,
        slot: &str,
    ) -> Result<(), String> {
        let _reply = match self.device.set_prop(clone, &clone_slot_property(slot)) {
            Ok(reply) => reply,
            Err(error) => {
                return Err(format!(
                    "the slot property of {clone} was refused ({error})"
                ));
            }
        };
        return Ok(());
    }

    /// What:
    ///  Write the clone's slot property and its origin snapshot mount request in one property request.
    /// Why:
    ///  OpenZFS sets every user property of one property list in one `dsl_props_set`,
    ///  so one request waits for one transaction group and not one for each property.
    ///
    /// # Errors
    /// The kernel refused the property write.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// device.setCloneSlotAndRequestOriginSnapshotMount(clone, slot, request);
    /// ```
    pub(crate) fn set_clone_slot_and_request_the_origin_snapshot_mount(
        &self,
        clone: &str,
        slot: &str,
        request: &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::OriginSnapshotMountRequest,
    ) -> Result<(), String> {
        let mut properties: NvList = clone_slot_property(slot);
        properties.add_str(ORIGIN_SNAPSHOT_MOUNT_PROPERTY, request_text(request));
        return match self.device.set_prop(clone, &properties) {
            Ok(_reply) => Ok(()),
            Err(error) => Err(format!(
                "the slot property and the origin snapshot mount request on {clone} were refused ({error})"
            )),
        };
    }

    /// Commit the pool's open transaction group and wait for it.
    ///
    /// # Errors
    /// The pool refused the sync or the gate refused again.
    pub(crate) fn sync_pool(
        &self,
        pool: &str,
    ) -> Result<(), String> {
        return match self.device.pool_sync(pool) {
            Ok(()) => Ok(()),
            Err(error) => Err(format!(
                "the storage pool {pool} did not finish its sync ({error})"
            )),
        };
    }

    /// The space this clone references that its origin snapshot does not.
    ///
    /// # Errors
    /// The pool refused the read.
    pub(crate) fn written_since(
        &self,
        clone: &str,
        snapshot: &str,
    ) -> Result<u64, String> {
        return match self.device.space_written(clone, snapshot) {
            Ok(bytes) => Ok(bytes),
            Err(error) => Err(format!(
                "the space `{clone}` wrote since `{snapshot}` cannot be read ({error})"
            )),
        };
    }

    /// The origin snapshot a clone dataset came from,
    /// when it is a clone.
    ///
    /// # Errors
    /// The dataset does not answer the pool.
    pub fn origin_of(
        &self,
        name: &str,
    ) -> Result<Option<String>, String> {
        let identity: DatasetIdentity = match self.device.objset_stats(name) {
            Ok(identity) => identity,
            Err(error) => {
                return Err(format!("{name} does not answer the pool ({error})"));
            }
        };
        let origin: String = identity.stats.origin();
        return Ok(match origin.is_empty() {
            true => None,
            false => Some(origin),
        });
    }

    /// One dataset's delegations and its ancestors',
    /// as the claim's own check reads them.
    ///
    /// # Errors
    /// The pool refused the read,
    /// or answered a shape this reader cannot represent.
    pub fn grants_at(
        &self,
        dataset: &str,
    ) -> Result<Vec<Grant>, String> {
        let reply: NvList = match self.device.get_fsacl(dataset) {
            Ok(reply) => reply,
            Err(error) => {
                return Err(format!(
                    "the delegations of {dataset} cannot be read ({error})"
                ));
            }
        };
        return match grants_of(&reply) {
            Ok(grants) => Ok(grants),
            Err(reason) => Err(format!(
                "the delegations of {dataset} are not a shape this reader represents ({reason})"
            )),
        };
    }

    /// Write one add's origin snapshot mount or unmount request on its clone.
    ///
    /// # Errors
    /// The kernel refused the property write.
    pub(crate) fn request_the_origin_snapshot_mount(
        &self,
        clone: &str,
        request: &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::OriginSnapshotMountRequest,
    ) -> Result<(), String> {
        let mut properties: NvList = NvList::new();
        properties.add_str(ORIGIN_SNAPSHOT_MOUNT_PROPERTY, request_text(request));
        return match self.device.set_prop(clone, &properties) {
            Ok(_reply) => Ok(()),
            Err(error) => Err(format!(
                "the origin snapshot mount request on {clone} was refused ({error})"
            )),
        };
    }

    /// Ask the handler for the clone's mount.
    ///
    /// # Errors
    /// The gate refused again,
    /// the device cannot be reopened,
    /// or the property write was refused.
    pub fn request_the_mount(
        &self,
        clone: &str,
        nonce: &RequestNonce,
    ) -> Result<(), String> {
        let writer: CloneIntentWriter = match CloneIntentWriter::open(&LiveGate, clone) {
            Ok(writer) => writer,
            Err(refusal) => {
                return Err(format!("the mount request cannot be written ({refusal:?})"));
            }
        };
        return match writer.request(&MountIntent {
            operation: MountOperation::Mount,
            nonce: nonce.clone(),
        }) {
            Ok(()) => Ok(()),
            Err(refusal) => Err(format!(
                "the mount request for {clone} was refused ({refusal:?}); the clone and its records stand, and the next sweep may still act on it"
            )),
        };
    }
}

// The route's identity read,
// which the managed lock's mounted arm compares a record's `cloneGuid=` with:
// one reader for one question,
// asked the way the add's own read-backs ask it,
// through the device this command already opened behind the gate.
impl DatasetGuidReads for OpenedDevice {
    fn guid_of(
        &self,
        dataset: &str,
    ) -> Result<DatasetGuid, String> {
        return match self.identity_of(dataset) {
            Ok(identity) => Ok(identity.guid),
            Err(error) => Err(error),
        };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_zfs_tests.rs"]
mod tests;
