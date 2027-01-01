//! What:
//!  The calls on the ZFS device that one owed destruction makes,
//! and this machine's typed device as their live answer.
//! Why:
//!  The destruction steps name only these calls,
//! so they stand apart from the steps that decide when each is made.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const snapshots = device.listedSnapshots(clone);
//! ```

/// What:
///  The trait of a device that destroys a batch of snapshots.
/// Why:
///  A device for an owed destruction must do that too,
///  so this file's trait requires it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SnapshotDestroyDevice } from './snapshot_batch_send';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::taking_snapshots_for_the_zfs_clone_route::snapshot_batch_send::SnapshotDestroyDevice;
/// What:
///  The error one call on the ZFS device answers with.
///  It comes from this repository's library that asks the OpenZFS kernel device directly.
/// Why:
///  Both calls hand the pool's own error on to the steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeviceError } from 'zfs-request-to-openzfs-kernel-device';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::DeviceError;
/// What:
///  The opened ZFS device of this machine,
///  from the same library.
/// Why:
///  It is the live answer of the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ZfsDevice } from 'zfs-request-to-openzfs-kernel-device';
/// ```
use monochromatic_zfs_request_to_openzfs_kernel_device::ZfsDevice;

/// What:
///  The live ZFS calls one owed destruction makes,
///  as a seam a control answers without opening the device.
/// Why:
///  A control proves the snapshot names come from the clone's live own snapshots rather than the plan's list,
///  which hourly snapshots can replace while an owed clone waits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface OwedCloneDevice {
///   listedSnapshots(clone): Array<[string, number]>;
///   destroySnaps(pool, names): void;
///   destroy(name, defer): void;
/// }
/// ```
pub(super) trait OwedCloneDevice: SnapshotDestroyDevice {
    /// Every live snapshot of the clone as its name and creation transaction group.
    fn listed_snapshots(
        &self,
        clone: &str,
    ) -> Result<Vec<(String, u64)>, DeviceError>;

    /// Destroy the clone's head.
    fn destroy(
        &self,
        name: &str,
        defer: bool,
    ) -> Result<(), DeviceError>;
}

impl OwedCloneDevice for ZfsDevice {
    fn listed_snapshots(
        &self,
        clone: &str,
    ) -> Result<Vec<(String, u64)>, DeviceError> {
        let mut listed_snapshots: Vec<(String, u64)> = Vec::new();
        let mut cursor: u64 = 0;
        loop {
            let Some(listed) = self.snapshot_list_next(clone, cursor)? else {
                break;
            };
            cursor = listed.cursor;
            listed_snapshots.push((listed.name, listed.stats.dds_creation_txg));
        }
        return Ok(listed_snapshots);
    }

    fn destroy(
        &self,
        name: &str,
        defer: bool,
    ) -> Result<(), DeviceError> {
        let _reply = ZfsDevice::destroy(self, name, defer)?;
        return Ok(());
    }
}
