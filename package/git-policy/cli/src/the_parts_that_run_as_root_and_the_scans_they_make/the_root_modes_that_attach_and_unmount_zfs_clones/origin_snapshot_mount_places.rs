//! What:
//!  Where one run keeps an origin snapshot mount's private folders and records,
//!  and the constants its paths and mount attributes are named by.
//! Why:
//!  The request handler and its proof read the same places and the same fixed modes,
//!  so they stand beside the handler in a file of their own.

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::PathBuf;

/// The folder the handler already owns and proves;
/// the private mount folders hang below it.
pub(crate) const ORIGIN_SNAPSHOT_MOUNTS_FOLDER: &str =
    "/run/git-worktree-clone-mount-sweeps/origin-snapshots";
/// The folder of the receipts that answer origin snapshot requests.
pub(crate) const ORIGIN_SNAPSHOT_RECEIPTS_FOLDER: &str =
    "/run/git-worktree-origin-snapshot-mount-results";
/// The folder the record of each standing or half-made snapshot mount lives in.
pub(super) const RECORDS_FOLDER_NAME: &str = "records";
/// The folder inside the account-owned private folder that the snapshot is mounted on.
pub(crate) const MOUNT_POINT_NAME: &str = "snapshot";
/// The mode of the base folder:
/// root owns it,
/// the account may traverse a known nonce name only.
pub(super) const BASE_MODE: u32 = 0o711;
/// The mode of the private mount folder and its mount point:
/// root owns it with read,
/// write and search,
/// the owning account gets search only through a named-user ACL entry,
/// and nobody else may enter,
/// list or exchange what stands in it.
/// A group bit alone would reach every account sharing the account's primary group.
pub(super) const MOUNT_FOLDER_MODE: u32 = 0o710;
/// The mode of the record folder:
/// root owns it with read,
/// write and search,
/// the owning account gets read and search through a named-user ACL entry,
/// and nobody else may list it.
pub(super) const RECORDS_FOLDER_MODE: u32 = 0o750;
/// The mode of one record file:
/// root owns it with read and write,
/// the owning account gets read through a named-user ACL entry,
/// and nobody else may read the nonce and paths it names.
pub(super) const RECORD_FILE_MODE: u32 = 0o640;
/// The bound of one record file.
pub(super) const MAXIMUM_RECORD_BYTES: usize = 4096;
/// The mount attributes of an origin snapshot mount.
pub(crate) const ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES: u64 = libc::MOUNT_ATTR_RDONLY
    | libc::MOUNT_ATTR_NOSUID
    | libc::MOUNT_ATTR_NODEV
    | libc::MOUNT_ATTR_NOEXEC;
/// Module tag for diagnostics.
pub(super) const TAG: &str = "originSnapshotMount";

/// The test-only stop switch that ends the handler right after the snapshot mount and before its record and receipt.
#[cfg(feature = "test-only-switches")]
pub(super) const ORIGIN_SNAPSHOT_STOP_AFTER_VARIABLE: &str =
    "CLI_GIT_TEST_ONLY_ORIGIN_SNAPSHOT_STOP_AFTER";

/// Where one run keeps its private mount folders and records.
#[derive(Clone, Debug)]
pub(crate) struct OriginSnapshotMountPlaces {
    /// The base folder under the handler's `/run` folder.
    pub(crate) base: PathBuf,
    /// The root folder's required owner;
    /// root live,
    /// a fixture's account in controls.
    pub(crate) root_owner: u32,
    /// The receipts folder.
    pub(crate) receipts: ReceiptsFolder,
    /// The clone mount results folder that already stands and may be written,
    /// where a refusal is filed under an origin-snapshot name when the origin snapshot
    /// results folder cannot be made.
    pub(crate) fallback_receipts: ReceiptsFolder,
}

impl OriginSnapshotMountPlaces {
    /// The installed places.
    pub(crate) fn live() -> Self {
        return OriginSnapshotMountPlaces {
            base: PathBuf::from(ORIGIN_SNAPSHOT_MOUNTS_FOLDER),
            root_owner: 0,
            receipts: ReceiptsFolder::at(PathBuf::from(ORIGIN_SNAPSHOT_RECEIPTS_FOLDER), 0),
            fallback_receipts: ReceiptsFolder::live(),
        };
    }

    /// Fixture places a control drives without `/run`.
    #[cfg(test)]
    pub(crate) fn at(
        base: PathBuf,
        root_owner: u32,
        receipts: ReceiptsFolder,
        fallback_receipts: ReceiptsFolder,
    ) -> Self {
        return OriginSnapshotMountPlaces {
            base,
            root_owner,
            receipts,
            fallback_receipts,
        };
    }

    /// The record folder below the base folder.
    pub(super) fn records(&self) -> PathBuf {
        return self.base.join(RECORDS_FOLDER_NAME);
    }

    /// The account-owned private folder a request nonce names.
    pub(super) fn private_path(
        &self,
        nonce: &RequestNonce,
    ) -> PathBuf {
        return self.base.join(nonce.as_str());
    }

    /// The mounted snapshot folder inside the account-owned private folder.
    pub(super) fn mount_path(
        &self,
        nonce: &RequestNonce,
    ) -> PathBuf {
        return self.private_path(nonce).join(MOUNT_POINT_NAME);
    }
}
