//! What:
//!  The pool,
//!  staging,
//!  unmount and cleanup operations one compare-clone cleanup makes,
//!  as a seam a host control answers without a ZFS pool.
//! Why:
//!  A host control proves every kill point clears itself without a ZFS pool,
//!  while the release answers every method with the production route.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface TheCompareCloneCleanup extends RemovalStagingFolder { liveClone; originOf; destroyClone; openUnmount; releaseStaging }
//! ```

use super::add_proof_recovery_slot_cleanup::wait_for_the_handler_slot_record_to_end;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs::OpenedDevice;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentity;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_zfs_pool_answers::ObjectIdentityReading;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_staging_folder::{
    LiveRemovalStagingFolder,
    RemovalStagingFolder,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::staged_unmount::clean_up_after_the_unmount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::live_removal_unmount::LiveRemovalUnmount;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::unmount_request::RemovalUnmount;
use std::path::Path;

/// What:
///  The pool,
///  staging and unmount operations one compare-clone cleanup makes.
/// Why:
///  A host control proves every kill point clears itself without a ZFS pool,
///  while the release answers every method with the production route.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheCompareCloneCleanup extends RemovalStagingFolder { liveClone; originOf; destroyClone; openUnmount; releaseStaging }
/// ```
pub(super) trait TheCompareCloneCleanup: RemovalStagingFolder {
    /// The live clone's identity,
    /// or nothing when the dataset does not answer.
    fn live_clone(
        &self,
        clone: &str,
    ) -> Result<Option<ObjectIdentity>, String>;
    /// The live clone's origin snapshot,
    /// or nothing when it has none.
    fn origin_of(
        &self,
        clone: &str,
    ) -> Result<Option<String>, String>;
    /// Destroy the clone after its unmount was proved.
    fn destroy_clone(
        &self,
        clone: &str,
        guid: DatasetGuid,
        createtxg: u64,
        snapshot: &str,
    ) -> Result<(), String>;
    /// Open the release unmount seam for one clone.
    fn open_unmount(
        &self,
        common_dir: &Path,
        clone: &str,
    ) -> Result<Box<dyn RemovalUnmount>, RemovalStop>;
    /// Clean this repository's staging evidence for the clone after the answer.
    fn release_staging(
        &self,
        common_dir: &Path,
        clone_guid: DatasetGuid,
    ) -> Vec<String>;
    /// Wait for the handler's slot identity record to end.
    fn wait_for_slot_record_end(
        &self,
        temp_slot: &str,
    ) -> bool;
    /// Whether the clone is mounted at its slot in this command's view.
    fn is_mounted(
        &self,
        destination: &Path,
        clone: &str,
    ) -> Result<bool, String>;
}

/// What:
///  The release answer to `TheCompareCloneCleanup`,
///  over the opened device and one staging attempt.
/// Why:
///  The staging claim holds this cleanup's attempt for the whole request,
///  and the release answers every pool and cleanup call directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const live = new LiveCompareCloneCleanup(device);
/// ```
pub(super) struct LiveCompareCloneCleanup<'a> {
    device: &'a OpenedDevice,
    staging: LiveRemovalStagingFolder,
}

impl<'a> LiveCompareCloneCleanup<'a> {
    /// The release cleanup over one opened device.
    pub(super) fn new(device: &'a OpenedDevice) -> LiveCompareCloneCleanup<'a> {
        return LiveCompareCloneCleanup {
            device,
            staging: LiveRemovalStagingFolder::new(),
        };
    }
}

impl RemovalStagingFolder for LiveCompareCloneCleanup<'_> {
    fn make_the_folder(
        &self,
        clone_guid: DatasetGuid,
        common_dir: &Path,
        nonce: &str,
    ) -> Result<(), RemovalStop> {
        return self.staging.make_the_folder(clone_guid, common_dir, nonce);
    }
}

impl TheCompareCloneCleanup for LiveCompareCloneCleanup<'_> {
    fn live_clone(
        &self,
        clone: &str,
    ) -> Result<Option<ObjectIdentity>, String> {
        return match self.device.identity_reading(clone) {
            ObjectIdentityReading::Present(identity) => Ok(Some(identity)),
            ObjectIdentityReading::Absent(_) => Ok(None),
            ObjectIdentityReading::Refused(reason) => Err(reason),
        };
    }
    fn origin_of(
        &self,
        clone: &str,
    ) -> Result<Option<String>, String> {
        return self.device.origin_of(clone);
    }
    fn destroy_clone(
        &self,
        clone: &str,
        guid: DatasetGuid,
        createtxg: u64,
        snapshot: &str,
    ) -> Result<(), String> {
        let _gone: Option<DatasetGuid> = self
            .device
            .destroy_the_clone_with_or_without_recorded_identity(
                clone,
                Some((guid, createtxg)),
                snapshot,
            )?;
        return Ok(());
    }
    fn open_unmount(
        &self,
        common_dir: &Path,
        clone: &str,
    ) -> Result<Box<dyn RemovalUnmount>, RemovalStop> {
        return Ok(Box::new(LiveRemovalUnmount::open(common_dir, clone)?));
    }
    fn release_staging(
        &self,
        common_dir: &Path,
        clone_guid: DatasetGuid,
    ) -> Vec<String> {
        return clean_up_after_the_unmount(common_dir, clone_guid);
    }
    fn wait_for_slot_record_end(
        &self,
        temp_slot: &str,
    ) -> bool {
        return wait_for_the_handler_slot_record_to_end(temp_slot);
    }
    fn is_mounted(
        &self,
        destination: &Path,
        clone: &str,
    ) -> Result<bool, String> {
        return match the_mount_at(destination, clone) {
            Ok(found) => Ok(found.is_some()),
            Err(said) => Err(said),
        };
    }
}
