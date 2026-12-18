//! What:
//!  The two calls of the shutdown pass that this build opens late:
//!  the `.claude/worktrees` identity the route recorded,
//!  and one clone's live GUID from the pool.
//! Why:
//!  The pass withdraws this boot's readiness before it decides anything,
//!  and a boot whose record proves nothing unmounts nothing and answers why
//!  (`crate::worktree_clone_shutdown_unmount_pass`,
//!  `the_boots_readiness`;
//!  `doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Boot and shutdown unit").
//!  A mount's own turn is the only caller of either call:
//!  the recorded identity when a mount stands at a slot of this boot's container,
//!  and the GUID when the kernel answers `EBUSY` for one.
//!  Opening the store or `/dev/zfs` before the pass runs would turn a shutdown with nothing to unmount into a refusal,
//!  and this boot's readiness record would stand through the shutdown,
//!  which is the one fact the pass exists to withdraw
//!  (`package/git-policy/cli/SPEC.md`,
//!  "The shutdown pass the gate's stop line runs").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! new StoreOpenedWhenRead('/var/lib/…/git-worktree-clone-slot-identities').recorded();
//! new DeviceOpenedWhenAsked().liveGuid('tank/…/clones/one');
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_folder_identity::CloneFolderIdentity;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::ZfsDatasetReader;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::{
    LiveDatasetGuids,
    LiveWorktreesFolder,
    WorktreesFolder,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::slot_walk_calls::DatasetGuids;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::OnceLock;

/// What:
///  The store the route recorded the `.claude/worktrees` identity in,
///  opened the first time the pass reads an identity from it.
/// Why:
///  The store is root's and is opened under root control once
///  (`LiveWorktreesFolder::open`),
///  so the open happens here and its refusal travels as the pass's own answer
///  for the mount that asked
///  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
///  "Descriptor mount and unmount":
///  "The mount must check the target folder's recorded identity").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const folder = new StoreOpenedWhenRead('/var/lib/…/git-worktree-clone-slot-identities');
/// folder.recorded(); // opens the store on the first call and keeps it
/// ```
pub(crate) struct StoreOpenedWhenRead {
    /// The store folder the route recorded the identities in.
    path: PathBuf,
    /// The store as it first opened,
    /// or why it could not be.
    opened: OnceLock<Result<LiveWorktreesFolder, String>>,
}

impl StoreOpenedWhenRead {
    /// A store at one path,
    /// which nothing opens until the pass reads an identity.
    pub(crate) fn at(path: &Path) -> Self {
        return StoreOpenedWhenRead {
            path: path.to_path_buf(),
            opened: OnceLock::new(),
        };
    }

    /// What:
    ///  Opens the folder once and answers the kept result.
    /// Why:
    ///  Every read of the pass sees the same proof of the folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const opened = this.opened ?? (this.opened = openStore(this.path));
    /// ```
    fn the_folder(&self) -> &Result<LiveWorktreesFolder, String> {
        loop {
            if let Some(existing) = self.opened.get() {
                return existing;
            }
            let opened = LiveWorktreesFolder::open(self.path.as_path());
            if self.opened.set(opened).is_ok()
                && let Some(cached) = self.opened.get()
            {
                return cached;
            }
        }
    }
}

impl WorktreesFolder for StoreOpenedWhenRead {
    fn recorded(&self) -> Result<CloneFolderIdentity, String> {
        let opened: &Result<LiveWorktreesFolder, String> = self.the_folder();
        return match opened {
            Ok(store) => store.recorded(),
            Err(said) => Err(said.clone()),
        };
    }
}

/// What:
///  One clone's live GUID,
///  read through a device this build opens the first time the pool is asked.
/// Why:
///  A holder scan is bound to the dataset's GUID,
///  and the GUID is asked only for a mount the kernel answered `EBUSY` for
///  (`crate::worktree_clone_shutdown_unmount_pass`,
///  `one_mounts_unmount`),
///  so a shutdown whose mounts all left never opens the device,
///  and a machine whose ZFS is already gone still withdraws this boot's readiness and says what it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guids = new DeviceOpenedWhenAsked();
/// guids.liveGuid('tank/…/clones/one'); // opens /dev/zfs on the first call and keeps it
/// ```
pub(crate) struct DeviceOpenedWhenAsked {
    /// The device as it first opened,
    /// or why it could not be.
    opened: OnceLock<Result<ZfsDatasetReader, String>>,
}

/// What:
///  Opens the ZFS device or reports why it could not open.
/// Why:
///  A holder scan opens the device on its first GUID question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// () => { try { return openZfsDevice(); } catch (error) { return String(error); } }
/// ```
fn open_the_device() -> Result<ZfsDatasetReader, String> {
    return match ZfsDatasetReader::open() {
        Ok(reader) => Ok(reader),
        Err(error) => Err(format!(
            "the handler could not open the ZFS device ({error}), so no clone's GUID could be read and no holder scan could be bound to one"
        )),
    };
}

impl DeviceOpenedWhenAsked {
    /// The device nothing opens until the pool is asked for a GUID.
    pub(crate) fn not_yet_opened() -> Self {
        return DeviceOpenedWhenAsked {
            opened: OnceLock::new(),
        };
    }
}

impl DatasetGuids for DeviceOpenedWhenAsked {
    fn live_guid(
        &self,
        dataset: &str,
    ) -> Result<DatasetGuid, String> {
        let opened: &Result<ZfsDatasetReader, String> = self.opened.get_or_init(open_the_device);
        return match opened {
            Ok(reader) => LiveDatasetGuids {
                reader,
            }
            .live_guid(dataset),
            Err(said) => Err(said.clone()),
        };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "shutdown_unmount_live_calls_tests.rs"]
mod tests;
