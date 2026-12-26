//! What:
//!  One record of an origin snapshot mount the handler made or began to make,
//!  its text and its reading.
//! Why:
//!  The record is written before the mount and read again after a restart,
//!  so both the mount proof and the reconcile share one file.

use super::origin_snapshot_mount_places::{
    MAXIMUM_RECORD_BYTES,
    OriginSnapshotMountPlaces,
    RECORD_FILE_MODE,
};
use std::sync::atomic::{
    AtomicU64,
    Ordering,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::os::unix::fs::{
    OpenOptionsExt as _,
    PermissionsExt as _,
};
use std::path::PathBuf;

/// One record of a snapshot mount the handler made or began to make.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct OriginSnapshotMountRecord {
    pub(crate) clone: String,
    pub(crate) slot: String,
    pub(crate) dataset_guid: DatasetGuid,
    pub(crate) nonce: RequestNonce,
    pub(crate) source: String,
    pub(crate) snapshot_guid: DatasetGuid,
    pub(crate) snapshot_createtxg: u64,
    pub(crate) account: u32,
    pub(crate) owner_pid: i64,
    pub(crate) owner_birth: String,
    pub(crate) mount_id: Option<u64>,
}

impl OriginSnapshotMountRecord {
    fn text(&self) -> String {
        let mount_id: String = match self.mount_id {
            Some(id) => id.to_string(),
            None => String::from("none"),
        };
        return format!(
            "v1\nclone={}\nslot={}\ndatasetGuid={}\nnonce={}\nsource={}\nsnapshotGuid={}\nsnapshotCreatetxg={}\naccount={}\nownerPid={}\nownerBirth={}\nmountId={}\n",
            self.clone,
            self.slot,
            self.dataset_guid.file_name(),
            self.nonce.as_str(),
            self.source,
            self.snapshot_guid.file_name(),
            self.snapshot_createtxg,
            self.account,
            self.owner_pid,
            self.owner_birth,
            mount_id
        );
    }

    fn parse(text: &str) -> Option<Self> {
        let mut lines = text.lines();
        if lines.next()? != "v1" {
            return None;
        }
        let mut clone: Option<String> = None;
        let mut slot: Option<String> = None;
        let mut dataset: Option<DatasetGuid> = None;
        let mut nonce: Option<RequestNonce> = None;
        let mut source: Option<String> = None;
        let mut snapshot: Option<DatasetGuid> = None;
        let mut createtxg: Option<u64> = None;
        let mut account: Option<u32> = None;
        let mut pid: Option<i64> = None;
        let mut birth: Option<String> = None;
        let mut mount_id: Option<Option<u64>> = None;
        for line in lines {
            let (key, value) = line.split_once('=')?;
            match key {
                "clone" => clone = Some(String::from(value)),
                "slot" => slot = Some(String::from(value)),
                "datasetGuid" => dataset = Some(DatasetGuid::parse(value).ok()?),
                "nonce" => nonce = Some(RequestNonce::parse(value).ok()?),
                "source" => source = Some(String::from(value)),
                "snapshotGuid" => snapshot = Some(DatasetGuid::parse(value).ok()?),
                "snapshotCreatetxg" => createtxg = value.parse::<u64>().ok(),
                "account" => account = value.parse::<u32>().ok(),
                "ownerPid" => pid = value.parse::<i64>().ok(),
                "ownerBirth" => birth = Some(String::from(value)),
                "mountId" => {
                    mount_id = Some(match value {
                        "none" => None,
                        other => Some(other.parse::<u64>().ok()?),
                    })
                }
                _ => return None,
            }
        }
        let clone: String = clone?;
        let slot: String = match slot {
            Some(value) => value,
            None => String::from(clone.rsplit('/').next().unwrap_or(clone.as_str())),
        };
        return Some(OriginSnapshotMountRecord {
            clone,
            slot,
            dataset_guid: dataset?,
            nonce: nonce?,
            source: source?,
            snapshot_guid: snapshot?,
            snapshot_createtxg: createtxg?,
            account: account?,
            owner_pid: pid?,
            owner_birth: birth?,
            mount_id: mount_id?,
        });
    }
}

/// The record file one clone's mount lives in.
fn record_path(
    places: &OriginSnapshotMountPlaces,
    dataset: DatasetGuid,
) -> PathBuf {
    return places.records().join(dataset.file_name());
}

/// Read one clone's record,
/// or nothing when it is absent.
pub(super) fn read_record(
    places: &OriginSnapshotMountPlaces,
    dataset: DatasetGuid,
) -> Result<Option<OriginSnapshotMountRecord>, String> {
    let path: PathBuf = record_path(places, dataset);
    let bytes: Vec<u8> =
        match crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(path.as_path(), MAXIMUM_RECORD_BYTES as u64) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(error) => {
                return Err(format!(
                    "the origin snapshot mount record {} could not be read ({error})",
                    path.display()
                ));
            }
        };
    let text: String = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_not_text) => {
            return Err(format!("the record {} is not UTF-8 text", path.display()));
        }
    };
    return match OriginSnapshotMountRecord::parse(text.as_str()) {
        Some(record) => Ok(Some(record)),
        None => Err(format!(
            "the record {} is not one this route wrote",
            path.display()
        )),
    };
}

/// Distinguishes the staging siblings of two writes one process makes.
static WRITE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Write one clone's record whole:
/// a sibling is filled and renamed over the record,
/// so a kill or a full `/run` mid-write leaves the earlier whole record and never a partial one every reader refuses.
/// The file is readable by root and the owning account alone:
/// it names the nonce,
/// so its mode gives the account read through a named-user ACL entry and everyone else nothing.
pub(super) fn write_record(
    places: &OriginSnapshotMountPlaces,
    record: &OriginSnapshotMountRecord,
) -> Result<(), String> {
    let path: PathBuf = record_path(places, record.dataset_guid);
    let attempt: u64 = WRITE_COUNTER.fetch_add(1, Ordering::Relaxed);
    let staging: PathBuf = places.records().join(format!(
        "{}.staging.{}.{attempt}",
        record.dataset_guid.file_name(),
        std::process::id()
    ));
    if let Err(error) = write_record_staging(places, record, staging.as_path(), path.as_path()) {
        let _stale: std::io::Result<()> = std::fs::remove_file(staging.as_path());
        return Err(format!(
            "the origin snapshot mount record {} could not be written ({error})",
            path.display()
        ));
    }
    return Ok(());
}

/// What:
///  Write the record into its staging sibling and rename it over `path`.
/// Why:
///  `write_record` hands the body to a named function instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeRecordStaging(places, record, staging, path): void {
///   const file = openExclusive(staging, 0o600);
///   file.setPermissions(0o600);
///   grantAccountAccess(file, 0o6, record.account, 0o4);
///   file.writeAll(record.text());
///   renameSync(staging, path);
/// }
/// ```
fn write_record_staging(
    places: &OriginSnapshotMountPlaces,
    record: &OriginSnapshotMountRecord,
    staging: &Path,
    path: &Path,
) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(RECORD_FILE_MODE)
        .open(staging)?;
    file.set_permissions(std::fs::Permissions::from_mode(RECORD_FILE_MODE))?;
    super::origin_snapshot_mount_folders::grant_account_access(&file, 0o6, record.account, 0o4)
        .map_err(std::io::Error::other)?;
    file.write_all(record.text().as_bytes())?;
    return std::fs::rename(staging, path);
}

/// Remove one clone's record when it is there.
pub(super) fn remove_record(
    places: &OriginSnapshotMountPlaces,
    dataset: DatasetGuid,
) -> Result<(), String> {
    let path: PathBuf = record_path(places, dataset);
    return match std::fs::remove_file(path.as_path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => {
            return Err(format!(
                "the origin snapshot mount record {} could not be removed ({error})",
                path.display()
            ));
        }
    };
}
