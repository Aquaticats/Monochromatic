//! What:
//!  The root half's work on an add's origin snapshot mount request:
//!  proving the request against the live pool,
//!  mounting the snapshot read-only at a private path under the handler's
//!  own `/run` folder,
//!  answering with a receipt,
//!  taking the mount away on its own unmount request,
//!  and reconciling a mount whose add,
//!  handler or boot left it behind.
//! Why:
//!  The owner chose that a new worktree is checked against the frozen copy
//!  (`doc/decision/owner-answers-of-2026-12-25-on-the-questions-backlog.md`).
//!  The snapshot is mounted read-only,
//!  no set-user-ID execution,
//!  no device
//!  nodes and no execution,
//!  under a per-request directory owned by the
//!  checkout's account alone,
//!  never under the live checkout and never through
//!  a link.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = answerOriginSnapshotRequest(request, verified, facts, reader);
//! reconcileOriginSnapshotMounts();
//! ```

use super::origin_snapshot_mount_request::{
    OriginSnapshotMountRequest,
    RequestReading,
    read_request,
};
use super::sweep_clone_check::VerifiedClone;
use super::sweep_covered_entry::the_required_owner;
use super::sweep_dataset_facts::CloneObjectFacts;
use super::sweep_dataset_reader::DatasetReader;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::mount_id_of;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::{
    open_root,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_walk_chain::open_directory_at_a_mount;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attach_the_clone::attach_with_attributes;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::MountOperation;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipt::{
    CloneMountReceipt,
    ReceiptMountIdentity,
    ReceiptOutcome,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_receipts_folder::ReceiptsFolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_owned_directory::make_and_prove;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::warn;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use std::ffi::OsStr;
use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::{
    Path,
    PathBuf,
};

/// The folder the handler already owns and proves;
/// the private mount folders hang below it.
pub(crate) const ORIGIN_SNAPSHOT_MOUNTS_FOLDER: &str =
    "/run/git-worktree-clone-mount-sweeps/origin-snapshots";
/// The folder of the receipts that answer origin snapshot requests.
pub(crate) const ORIGIN_SNAPSHOT_RECEIPTS_FOLDER: &str =
    "/run/git-worktree-origin-snapshot-mount-results";
/// The folder the record of each standing or half-made snapshot mount lives in.
const RECORDS_FOLDER_NAME: &str = "records";
/// The folder inside the account-owned private folder that the snapshot is mounted on.
pub(crate) const MOUNT_POINT_NAME: &str = "snapshot";
/// The mode of the base folder:
/// root owns it,
/// the account may traverse a known nonce name only.
const BASE_MODE: u32 = 0o711;
/// The mode of the record folder and the private mount folder.
const PRIVATE_MODE: u32 = 0o700;
/// The bound of one record file.
const MAXIMUM_RECORD_BYTES: usize = 4096;
/// The mount attributes of an origin snapshot mount.
pub(crate) const ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES: u64 = libc::MOUNT_ATTR_RDONLY
    | libc::MOUNT_ATTR_NOSUID
    | libc::MOUNT_ATTR_NODEV
    | libc::MOUNT_ATTR_NOEXEC;
/// Module tag for diagnostics.
const TAG: &str = "originSnapshotMount";

/// The test-only stop switch that ends the handler right after the snapshot mount and before its record and receipt.
#[cfg(feature = "test-only-switches")]
const ORIGIN_SNAPSHOT_STOP_AFTER_VARIABLE: &str = "CLI_GIT_TEST_ONLY_ORIGIN_SNAPSHOT_STOP_AFTER";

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
}

impl OriginSnapshotMountPlaces {
    /// The installed places.
    pub(crate) fn live() -> Self {
        return OriginSnapshotMountPlaces {
            base: PathBuf::from(ORIGIN_SNAPSHOT_MOUNTS_FOLDER),
            root_owner: 0,
            receipts: ReceiptsFolder::at(PathBuf::from(ORIGIN_SNAPSHOT_RECEIPTS_FOLDER), 0),
        };
    }

    /// Fixture places a control drives without `/run`.
    #[cfg(test)]
    pub(crate) fn at(
        base: PathBuf,
        root_owner: u32,
        receipts: ReceiptsFolder,
    ) -> Self {
        return OriginSnapshotMountPlaces {
            base,
            root_owner,
            receipts,
        };
    }

    /// The record folder below the base folder.
    pub(crate) fn records(&self) -> PathBuf {
        return self.base.join(RECORDS_FOLDER_NAME);
    }

    /// The account-owned private folder a request nonce names.
    pub(crate) fn private_path(
        &self,
        nonce: &RequestNonce,
    ) -> PathBuf {
        return self.base.join(nonce.as_str());
    }

    /// The mounted snapshot folder inside the account-owned private folder.
    pub(crate) fn mount_path(
        &self,
        nonce: &RequestNonce,
    ) -> PathBuf {
        return self.private_path(nonce).join(MOUNT_POINT_NAME);
    }
}

/// The calls the handler makes on the kernel's mounts,
/// so a control can answer them.
pub(crate) trait OriginSnapshotMountCalls {
    /// Mount one source at the held private folder,
    /// answering its mount id.
    fn mount(
        &self,
        source: &str,
        folder: &File,
        attributes: u64,
    ) -> Result<u64, String>;
    /// Unmount the snapshot mount below the held account-owned folder.
    /// The error is the errno and its words.
    fn unmount(
        &self,
        parent: &File,
        name: &str,
    ) -> Result<(), (i32, String)>;
    /// The mount id of the held folder.
    fn mount_id(
        &self,
        folder: &File,
    ) -> Result<u64, String>;
    /// Remove the now-empty private folder below the base folder.
    fn remove_dir(
        &self,
        base: &File,
        name: &str,
    ) -> Result<(), String>;
}

/// The release calls.
pub(crate) struct LiveOriginSnapshotMountCalls;

impl OriginSnapshotMountCalls for LiveOriginSnapshotMountCalls {
    fn mount(
        &self,
        source: &str,
        folder: &File,
        attributes: u64,
    ) -> Result<u64, String> {
        match attach_with_attributes(source, folder, attributes) {
            Ok(attached) => return Ok(attached.mount_id),
            Err(refusal) => return Err(refusal.message()),
        }
    }

    fn unmount(
        &self,
        parent: &File,
        name: &str,
    ) -> Result<(), (i32, String)> {
        let named: std::ffi::CString =
            std::ffi::CString::new(format!("/proc/self/fd/{}/{}", parent.as_raw_fd(), name))
                .expect("no NUL in the mount path");
        let taken: libc::c_int = unsafe { libc::umount2(named.as_ptr(), 0) };
        if taken == 0 {
            return Ok(());
        }
        return Err((
            std::io::Error::last_os_error().raw_os_error().unwrap_or(0),
            format!("umount2 answered {}", std::io::Error::last_os_error()),
        ));
    }

    fn mount_id(
        &self,
        folder: &File,
    ) -> Result<u64, String> {
        return mount_id_of(folder).map_err(|error| return error.to_string());
    }

    fn remove_dir(
        &self,
        base: &File,
        name: &str,
    ) -> Result<(), String> {
        let parent: File = match open_directory_at_a_mount(base, OsStr::new(name)) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => return Err(error.to_string()),
        };
        // What: a mount standing at the snapshot mount point must refuse before any folder goes.
        // Why:  removing a folder while its mount stands hides the mount from later unmount paths and keeps the origin snapshot busy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const point = openMountPoint(parent);
        // if (point && mountId(point) !== mountId(base)) throw new Error('still mounted');
        // ```
        if let Some(point) = open_mount_point(&parent)? {
            let base_id: u64 = mount_id_of(base).map_err(|error| return error.to_string())?;
            let point_id: u64 = mount_id_of(&point).map_err(|error| return error.to_string())?;
            if point_id != base_id {
                return Err(format!(
                    "the snapshot mount in `{name}` still stands as mount {point_id}, so its folder stays"
                ));
            }
        }
        match rustix::fs::unlinkat(
            &parent,
            OsStr::new(MOUNT_POINT_NAME),
            rustix::fs::AtFlags::REMOVEDIR,
        ) {
            Ok(()) => {}
            Err(error) if error.raw_os_error() == libc::ENOENT => {}
            Err(error) => return Err(error.to_string()),
        }
        return match rustix::fs::unlinkat(base, OsStr::new(name), rustix::fs::AtFlags::REMOVEDIR) {
            Ok(()) => Ok(()),
            Err(error) => Err(error.to_string()),
        };
    }
}

/// One record of a snapshot mount the handler made or began to make.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct OriginSnapshotMountRecord {
    pub(crate) clone: String,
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
            "v1\nclone={}\ndatasetGuid={}\nnonce={}\nsource={}\nsnapshotGuid={}\nsnapshotCreatetxg={}\naccount={}\nownerPid={}\nownerBirth={}\nmountId={}\n",
            self.clone,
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
        return Some(OriginSnapshotMountRecord {
            clone: clone?,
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
fn read_record(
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
    let text: String = String::from_utf8(bytes)
        .map_err(|_error| return format!("the record {} is not UTF-8 text", path.display()))?;
    return OriginSnapshotMountRecord::parse(text.as_str())
        .map(Some)
        .ok_or_else(|| {
            return format!("the record {} is not one this route wrote", path.display());
        });
}

/// Write one clone's record whole.
fn write_record(
    places: &OriginSnapshotMountPlaces,
    record: &OriginSnapshotMountRecord,
) -> Result<(), String> {
    let path: PathBuf = record_path(places, record.dataset_guid);
    return std::fs::write(path.as_path(), record.text().as_bytes()).map_err(|error| {
        return format!(
            "the origin snapshot mount record {} could not be written ({error})",
            path.display()
        );
    });
}

/// Remove one clone's record when it is there.
fn remove_record(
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

/// Make and prove the folders and return the base folder's descriptor.
fn prepare_base(places: &OriginSnapshotMountPlaces) -> Result<File, String> {
    if let Err(refusal) = make_and_prove(places.base.as_path(), places.root_owner, BASE_MODE) {
        return Err(format!(
            "the origin snapshot mount base folder {} cannot be used ({refusal:?})",
            places.base.display()
        ));
    }
    let records: PathBuf = places.records();
    if let Err(refusal) = make_and_prove(records.as_path(), places.root_owner, PRIVATE_MODE) {
        return Err(format!(
            "the origin snapshot mount record folder {} cannot be used ({refusal:?})",
            records.display()
        ));
    }
    if let Err(refusal) = places.receipts.prepare() {
        return Err(format!(
            "the origin snapshot mount receipt folder {} cannot be used ({})",
            places.receipts.directory().display(),
            refusal.message()
        ));
    }
    return open_root(places.base.as_path()).map_err(|error| {
        return format!(
            "the origin snapshot mount base folder {} cannot be opened without a link ({error})",
            places.base.display()
        );
    });
}

/// Whether one path lies on or below another,
/// lexically and by its real path.
fn path_on_or_below(
    candidate: &Path,
    folder: &Path,
) -> bool {
    if candidate == folder || candidate.starts_with(folder) || folder.starts_with(candidate) {
        return true;
    }
    let real_candidate: PathBuf =
        std::fs::canonicalize(candidate).unwrap_or_else(|_| return candidate.to_path_buf());
    let real_folder: PathBuf =
        std::fs::canonicalize(folder).unwrap_or_else(|_| return folder.to_path_buf());
    return real_candidate == real_folder
        || real_candidate.starts_with(&real_folder)
        || real_folder.starts_with(&real_candidate);
}

/// Create the private folder under the held base folder and give it to the account alone.
fn make_private_folder(
    base: &File,
    name: &str,
    account: u32,
) -> Result<File, String> {
    if let Err(error) = rustix::fs::mkdirat(
        base,
        OsStr::new(name),
        rustix::fs::Mode::from_bits_truncate(PRIVATE_MODE),
    ) {
        return Err(format!(
            "the private snapshot folder `{name}` could not be created ({error})"
        ));
    }
    let folder: File = match rustix::fs::openat(
        base,
        OsStr::new(name),
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::DIRECTORY
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )
    .map(File::from)
    {
        Ok(folder) => folder,
        Err(error) => {
            return Err(format!(
                "the private snapshot folder `{name}` could not be reopened ({error})"
            ));
        }
    };
    if let Err(error) =
        rustix::fs::fchmod(&folder, rustix::fs::Mode::from_bits_truncate(PRIVATE_MODE))
    {
        return Err(format!(
            "the private snapshot folder `{name}` could not be made private ({error})"
        ));
    }
    let changed: libc::c_int = unsafe {
        libc::fchown(
            folder.as_raw_fd(),
            account as libc::uid_t,
            account as libc::gid_t,
        )
    };
    if changed != 0 {
        return Err(format!(
            "the private snapshot folder `{name}` could not be given to account {account} ({})",
            std::io::Error::last_os_error()
        ));
    }
    let facts: std::fs::Metadata = match folder.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(format!(
                "the private snapshot folder `{name}` could not be read back ({error})"
            ));
        }
    };
    if facts.uid() != account || facts.mode() & 0o7777 != PRIVATE_MODE {
        return Err(format!(
            "the private snapshot folder `{name}` is owner {} mode {:04o}, not account {account} mode {PRIVATE_MODE:04o}",
            facts.uid(),
            facts.mode() & 0o7777
        ));
    }
    if let Err(error) = rustix::fs::mkdirat(
        &folder,
        OsStr::new(MOUNT_POINT_NAME),
        rustix::fs::Mode::from_bits_truncate(PRIVATE_MODE),
    ) {
        return Err(format!(
            "the mount point `{MOUNT_POINT_NAME}` in the private snapshot folder `{name}` could not be created ({error})"
        ));
    }
    let mount_point: File = match rustix::fs::openat(
        &folder,
        OsStr::new(MOUNT_POINT_NAME),
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::DIRECTORY
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )
    .map(File::from)
    {
        Ok(mount_point) => mount_point,
        Err(error) => {
            return Err(format!(
                "the mount point `{MOUNT_POINT_NAME}` in the private snapshot folder `{name}` could not be opened ({error})"
            ));
        }
    };
    return Ok(mount_point);
}

/// Open the private folder of one standing mount without following a link and crossing that one mount.
fn open_standing_parent(
    base: &File,
    name: &str,
) -> Result<Option<File>, String> {
    return match open_directory_at_a_mount(base, OsStr::new(name)) {
        Ok(folder) => Ok(Some(folder)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "the private snapshot folder `{name}` could not be opened ({error})"
        )),
    };
}

fn open_mount_point(parent: &File) -> Result<Option<File>, String> {
    return match rustix::fs::openat(
        parent,
        OsStr::new(MOUNT_POINT_NAME),
        rustix::fs::OFlags::RDONLY
            | rustix::fs::OFlags::DIRECTORY
            | rustix::fs::OFlags::NOFOLLOW
            | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )
    .map(File::from)
    {
        Ok(found) => Ok(Some(found)),
        Err(error) if error.raw_os_error() == libc::ENOENT => Ok(None),
        Err(error) => Err(format!(
            "the mount point of the private snapshot folder could not be opened ({error})"
        )),
    };
}

/// Whether the owner recorded in one request still runs with that birth identity.
pub(crate) fn owner_still_runs(
    pid: i64,
    birth: &str,
) -> bool {
    return match process_birth_identity(pid) {
        Ok(Some(current)) => current == birth,
        Ok(None) | Err(_) => false,
    };
}

/// One receipt for one request,
/// with no mount identity unless it reports one.
fn receipt_of(
    verified: &VerifiedClone,
    nonce: &RequestNonce,
    operation: MountOperation,
    outcome: ReceiptOutcome,
    mount: Option<ReceiptMountIdentity>,
    failed_step: Option<&str>,
    errno: Option<String>,
    said: Option<String>,
    boot: &str,
    time: &str,
) -> CloneMountReceipt {
    return CloneMountReceipt {
        dataset: verified.dataset,
        operation,
        nonce: nonce.clone(),
        outcome,
        mount,
        failed_step: failed_step.map(String::from),
        errno,
        said,
        boot: String::from(boot),
        time: String::from(time),
    };
}

/// File one refusal receipt for a request that could not be honoured.
fn refuse_with_receipt(
    places: &OriginSnapshotMountPlaces,
    verified: &VerifiedClone,
    nonce: &RequestNonce,
    operation: MountOperation,
    step: &str,
    said: String,
    boot: &str,
    time: &str,
) -> Result<String, String> {
    let receipt: CloneMountReceipt = receipt_of(
        verified,
        nonce,
        operation,
        ReceiptOutcome::Refused,
        None,
        Some(step),
        None,
        Some(said.clone()),
        boot,
        time,
    );
    if let Err(refusal) = places.receipts.publish(&receipt) {
        return Err(format!(
            "the origin snapshot mount refusal could not be filed ({})",
            refusal.message()
        ));
    }
    return Ok(format!(
        "origin snapshot request for `{}` refused at {step}: {said}",
        verified.dataset_name
    ));
}

/// Prove one request against the live pool and the checkout's account.
fn prove_request(
    request: &OriginSnapshotMountRequest,
    verified: &VerifiedClone,
    facts: &CloneObjectFacts,
    reader: &dyn DatasetReader,
    checkout: &Path,
    checkout_dataset: &str,
) -> Result<(), (&'static str, String)> {
    if request.dataset_guid != verified.dataset {
        return Err((
            "dataset-guid",
            format!(
                "the request names dataset GUID {}, and the pool shows {} for `{}`",
                request.dataset_guid.file_name(),
                verified.dataset.file_name(),
                verified.dataset_name
            ),
        ));
    }
    let prefix: String = format!("{checkout_dataset}@");
    if !facts.origin.starts_with(prefix.as_str()) {
        return Err((
            "snapshot-dataset",
            format!(
                "the request names a snapshot of `{checkout_dataset}`, and the clone's origin is `{}`",
                facts.origin
            ),
        ));
    }
    let identity = match reader.identity(facts.origin.as_str()) {
        Ok(identity) => identity,
        Err(failure) => {
            return Err((
                "snapshot-read",
                format!(
                    "the origin snapshot `{}` could not be read from the pool ({})",
                    facts.origin,
                    failure.message()
                ),
            ));
        }
    };
    if identity.stats.dds_is_snapshot == 0 {
        return Err((
            "snapshot-identity",
            format!("`{}` is not a snapshot in the pool", facts.origin),
        ));
    }
    if identity.stats.dds_guid != request.snapshot_guid.value() {
        return Err((
            "snapshot-guid",
            format!(
                "the request names snapshot GUID {}, and the pool shows {} for `{}`",
                request.snapshot_guid.file_name(),
                identity.stats.dds_guid,
                facts.origin
            ),
        ));
    }
    if identity.stats.dds_creation_txg != request.snapshot_createtxg {
        return Err((
            "snapshot-createtxg",
            format!(
                "the request names creation transaction {}, and the pool shows {} for `{}`",
                request.snapshot_createtxg, identity.stats.dds_creation_txg, facts.origin
            ),
        ));
    }
    let account: u32 = match the_required_owner(checkout) {
        Ok(account) => account,
        Err(refusal) => {
            return Err((
                "account",
                format!(
                    "the account that owns the checkout could not be read ({})",
                    refusal.message()
                ),
            ));
        }
    };
    if request.account != account {
        return Err((
            "account",
            format!(
                "the request names account {}, and the checkout belongs to account {account}",
                request.account
            ),
        ));
    }
    if !owner_still_runs(request.owner_pid, request.owner_birth.as_str()) {
        return Err((
            "owner-gone",
            format!(
                "the add process {} with birth identity `{}` no longer runs, so its snapshot mount is refused",
                request.owner_pid, request.owner_birth
            ),
        ));
    }
    return Ok(());
}

/// Mount the snapshot for a proved mount request.
fn mount_for_request(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    request: &OriginSnapshotMountRequest,
    verified: &VerifiedClone,
    facts: &CloneObjectFacts,
    checkout: &Path,
    boot: &str,
    time: &str,
) -> Result<String, String> {
    let base: File = prepare_base(places)?;
    let private: PathBuf = places.mount_path(&request.nonce);
    if path_on_or_below(private.as_path(), checkout) {
        let said: String = format!(
            "the private snapshot path {} would stand on or below the live checkout {}",
            private.display(),
            checkout.display()
        );
        return refuse_with_receipt(
            places,
            verified,
            &request.nonce,
            MountOperation::Mount,
            "private-place",
            said,
            boot,
            time,
        );
    }
    if let Some(existing) = read_record(places, verified.dataset)? {
        if existing.nonce == request.nonce {
            if let Some(mount_id) = existing.mount_id {
                let mount: ReceiptMountIdentity = ReceiptMountIdentity {
                    mount_id,
                    device: 0,
                    inode: 0,
                    source: existing.source.clone(),
                    canonical_path: private.display().to_string(),
                };
                let receipt: CloneMountReceipt = receipt_of(
                    verified,
                    &request.nonce,
                    MountOperation::Mount,
                    ReceiptOutcome::Done,
                    Some(mount),
                    None,
                    None,
                    None,
                    boot,
                    time,
                );
                places
                    .receipts
                    .publish(&receipt)
                    .map_err(|error| return error.message())?;
                return Ok(format!(
                    "origin snapshot `{}` already mounted at {} for `{}`",
                    facts.origin,
                    private.display(),
                    verified.dataset_name
                ));
            }
        } else {
            let said: String = format!(
                "another origin snapshot mount for `{}` stands under nonce {}, so this request does not replace it",
                verified.dataset_name,
                existing.nonce.as_str()
            );
            return refuse_with_receipt(
                places,
                verified,
                &request.nonce,
                MountOperation::Mount,
                "mount-present",
                said,
                boot,
                time,
            );
        }
    }
    let folder: File = match make_private_folder(&base, request.nonce.as_str(), request.account) {
        Ok(folder) => folder,
        Err(said) => {
            return refuse_with_receipt(
                places,
                verified,
                &request.nonce,
                MountOperation::Mount,
                "private-folder",
                said,
                boot,
                time,
            );
        }
    };
    let mut record: OriginSnapshotMountRecord = OriginSnapshotMountRecord {
        clone: verified.dataset_name.clone(),
        dataset_guid: verified.dataset,
        nonce: request.nonce.clone(),
        source: facts.origin.clone(),
        snapshot_guid: request.snapshot_guid,
        snapshot_createtxg: request.snapshot_createtxg,
        account: request.account,
        owner_pid: request.owner_pid,
        owner_birth: request.owner_birth.clone(),
        mount_id: None,
    };
    write_record(places, &record)?;
    let mounted: Result<u64, String> = calls.mount(
        facts.origin.as_str(),
        &folder,
        ORIGIN_SNAPSHOT_MOUNT_ATTRIBUTES,
    );
    let mount_id: u64 = match mounted {
        Ok(id) => id,
        Err(said) => {
            // What: a mount the attach placed before its refusal is unmounted before any folder goes.
            // Why:  a failed mount call can still leave the mount standing, and removing its folder would keep the origin snapshot busy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (mountStanding(base, folder)) await unmountItsParent();
            // if (!unmounted) return refuseWithReceipt(...); // keep folder and record for the next sweep
            // removeDir(base, nonce); removeRecord(dataset);
            // ```
            let base_id: Option<u64> = calls.mount_id(&base).ok();
            let mount_stands: bool = match calls.mount_id(&folder) {
                Ok(folder_id) => base_id != Some(folder_id),
                Err(_unreadable) => true,
            };
            let mut unmount_failed: Option<String> = None;
            if mount_stands {
                match open_standing_parent(&base, request.nonce.as_str()) {
                    Ok(Some(parent)) => {
                        if let Err((_errno, why)) = calls.unmount(&parent, MOUNT_POINT_NAME) {
                            unmount_failed = Some(why);
                        }
                    }
                    Ok(None) => {}
                    Err(why) => unmount_failed = Some(why),
                }
            }
            if let Some(why) = unmount_failed {
                warn(
                    TAG,
                    format!(
                        "the refused origin snapshot mount of `{}` at {} is still mounted, so its folder and record stay for the next sweep: {why}",
                        verified.dataset_name,
                        places.mount_path(&request.nonce).display()
                    )
                    .as_str(),
                );
            } else {
                let _ = calls.remove_dir(&base, request.nonce.as_str());
                let _ = remove_record(places, verified.dataset);
            }
            return refuse_with_receipt(
                places,
                verified,
                &request.nonce,
                MountOperation::Mount,
                "mount",
                said,
                boot,
                time,
            );
        }
    };
    #[cfg(feature = "test-only-switches")]
    if crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches::text(ORIGIN_SNAPSHOT_STOP_AFTER_VARIABLE).as_deref() == Some("mount") {
        std::process::exit(137);
    }
    record.mount_id = Some(mount_id);
    write_record(places, &record)?;
    let folder_facts: std::fs::Metadata = match folder.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(format!(
                "the mounted snapshot folder {} could not be read ({error})",
                private.display()
            ));
        }
    };
    let identity: ReceiptMountIdentity = ReceiptMountIdentity {
        mount_id,
        device: folder_facts.dev(),
        inode: folder_facts.ino(),
        source: facts.origin.clone(),
        canonical_path: private.display().to_string(),
    };
    let receipt: CloneMountReceipt = receipt_of(
        verified,
        &request.nonce,
        MountOperation::Mount,
        ReceiptOutcome::Done,
        Some(identity),
        None,
        None,
        None,
        boot,
        time,
    );
    places.receipts.publish(&receipt).map_err(|refusal| {
        return format!(
            "the origin snapshot mount receipt could not be filed ({})",
            refusal.message()
        );
    })?;
    return Ok(format!(
        "origin snapshot `{}` mounted at {} for `{}`",
        facts.origin,
        private.display(),
        verified.dataset_name
    ));
}

/// Unmount the snapshot for a proved unmount request.
fn unmount_for_request(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    request: &OriginSnapshotMountRequest,
    verified: &VerifiedClone,
    facts: &CloneObjectFacts,
    boot: &str,
    time: &str,
) -> Result<String, String> {
    let base: File = prepare_base(places)?;
    let record: OriginSnapshotMountRecord = match read_record(places, verified.dataset)? {
        Some(record) => record,
        None => {
            let receipt: CloneMountReceipt = receipt_of(
                verified,
                &request.nonce,
                MountOperation::Unmount,
                ReceiptOutcome::Done,
                None,
                None,
                None,
                None,
                boot,
                time,
            );
            places
                .receipts
                .publish(&receipt)
                .map_err(|error| return error.message())?;
            return Ok(format!(
                "origin snapshot of `{}` already unmounted",
                verified.dataset_name
            ));
        }
    };
    if record.source != facts.origin
        || record.snapshot_guid != request.snapshot_guid
        || record.snapshot_createtxg != request.snapshot_createtxg
        || record.account != request.account
    {
        let said: String = String::from(
            "the standing snapshot mount record names another snapshot, transaction or account than this request",
        );
        return refuse_with_receipt(
            places,
            verified,
            &request.nonce,
            MountOperation::Unmount,
            "record-identity",
            said,
            boot,
            time,
        );
    }
    let parent: File = match open_standing_parent(&base, record.nonce.as_str())? {
        Some(parent) => parent,
        None => {
            remove_record(places, verified.dataset)?;
            let receipt: CloneMountReceipt = receipt_of(
                verified,
                &request.nonce,
                MountOperation::Unmount,
                ReceiptOutcome::Done,
                None,
                None,
                None,
                None,
                boot,
                time,
            );
            places
                .receipts
                .publish(&receipt)
                .map_err(|error| return error.message())?;
            return Ok(format!(
                "origin snapshot of `{}` was already gone",
                verified.dataset_name
            ));
        }
    };
    if let Err((errno, said)) = calls.unmount(&parent, MOUNT_POINT_NAME) {
        let receipt: CloneMountReceipt = receipt_of(
            verified,
            &request.nonce,
            MountOperation::Unmount,
            ReceiptOutcome::Cancelled,
            None,
            Some("unmount"),
            Some(errno.to_string()),
            Some(said.clone()),
            boot,
            time,
        );
        places
            .receipts
            .publish(&receipt)
            .map_err(|error| return error.message())?;
        return Err(format!(
            "the origin snapshot `{}` at {} is still mounted and the next sweep will report it again: {said}",
            facts.origin,
            places.mount_path(&record.nonce).display()
        ));
    }
    remove_record(places, verified.dataset)?;
    let _ = calls.remove_dir(&base, record.nonce.as_str());
    let receipt: CloneMountReceipt = receipt_of(
        verified,
        &request.nonce,
        MountOperation::Unmount,
        ReceiptOutcome::Done,
        None,
        None,
        None,
        None,
        boot,
        time,
    );
    places
        .receipts
        .publish(&receipt)
        .map_err(|error| return error.message())?;
    return Ok(format!(
        "origin snapshot `{}` unmounted for `{}`",
        facts.origin, verified.dataset_name
    ));
}

/// Answer one clone's origin snapshot mount property.
/// Returns nothing when the clone carries no local request.
pub(crate) fn answer_origin_snapshot_request(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    facts: &CloneObjectFacts,
    verified: &VerifiedClone,
    reader: &dyn DatasetReader,
    checkout: &Path,
    checkout_dataset: &str,
    boot: &str,
    time: &str,
) -> Result<Option<String>, String> {
    let request: OriginSnapshotMountRequest = match read_request(
        Some(&facts.properties),
        facts.name.as_str(),
    ) {
        RequestReading::Absent => return Ok(None),
        RequestReading::Inherited {
            from,
        } => {
            warn(
                    TAG,
                    format!(
                        "the origin snapshot mount request of `{}` is inherited from {from} and authorizes nothing",
                        facts.name
                    )
                    .as_str(),
                );
            return Ok(None);
        }
        RequestReading::Refused(refusal) => {
            let said: String = refusal.message();
            warn(TAG, said.as_str());
            return Err(said);
        }
        RequestReading::Request(request) => request,
    };
    if let Err((step, said)) = prove_request(
        &request,
        verified,
        facts,
        reader,
        checkout,
        checkout_dataset,
    ) {
        warn(TAG, said.as_str());
        return refuse_with_receipt(
            places,
            verified,
            &request.nonce,
            request.operation,
            step,
            said,
            boot,
            time,
        )
        .map(Some);
    }
    return match request.operation {
        MountOperation::Mount => mount_for_request(
            places, calls, &request, verified, facts, checkout, boot, time,
        )
        .map(Some),
        MountOperation::Unmount => {
            unmount_for_request(places, calls, &request, verified, facts, boot, time).map(Some)
        }
    };
}

/// Unmount one recorded snapshot mount and remove its record and folder.
fn take_record_away(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    base: &File,
    record: &OriginSnapshotMountRecord,
    why: &str,
) {
    let name: &str = record.nonce.as_str();
    let folder: Option<File> = match open_standing_parent(base, name) {
        Ok(folder) => folder,
        Err(said) => {
            warn(
                TAG,
                format!(
                    "the origin snapshot mount of `{}` at {}: {said}",
                    record.clone,
                    places.mount_path(&record.nonce).display()
                )
                .as_str(),
            );
            return;
        }
    };
    if let Some(held) = folder
        && let Err((_errno, said)) = calls.unmount(&held, MOUNT_POINT_NAME)
    {
        warn(TAG, format!("the origin snapshot mount of `{}` at {} is still mounted ({why}) and the sweep goes on without it: {said}", record.clone, places.mount_path(&record.nonce).display()).as_str());
        return;
    }
    if let Err(error) = remove_record(places, record.dataset_guid) {
        warn(TAG, error.as_str());
    }
    if let Err(error) = calls.remove_dir(base, name) {
        warn(
            TAG,
            format!(
                "the private snapshot folder {} could not be removed: {error}",
                places.mount_path(&record.nonce).display()
            )
            .as_str(),
        );
    }
}

/// Reconcile records left by an add killed,
/// a handler killed or an earlier sweep before anything asks.
pub(crate) fn reconcile_origin_snapshot_mounts(
    places: &OriginSnapshotMountPlaces,
    calls: &dyn OriginSnapshotMountCalls,
    boot: &str,
    time: &str,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let records: PathBuf = places.records();
    if !records.exists() {
        return lines;
    }
    let base: File = match prepare_base(places) {
        Ok(base) => base,
        Err(said) => {
            warn(TAG, said.as_str());
            return lines;
        }
    };
    let entries = match std::fs::read_dir(records.as_path()) {
        Ok(entries) => entries,
        Err(error) => {
            warn(
                TAG,
                format!(
                    "the origin snapshot mount record folder {} could not be listed ({error})",
                    records.display()
                )
                .as_str(),
            );
            return lines;
        }
    };
    let base_id: u64 = calls.mount_id(&base).unwrap_or(0);
    for entry in entries.flatten() {
        let Some(dataset) = DatasetGuid::parse(entry.file_name().to_string_lossy().as_ref()).ok()
        else {
            continue;
        };
        let record: OriginSnapshotMountRecord = match read_record(places, dataset) {
            Ok(Some(record)) => record,
            Ok(None) => continue,
            Err(said) => {
                warn(TAG, said.as_str());
                continue;
            }
        };
        let live: bool = owner_still_runs(record.owner_pid, record.owner_birth.as_str());
        if !live {
            lines.push(format!(
                "origin-snapshot-mount: the add process {} that mounted `{}` at {} no longer runs, so the sweep takes the mount away",
                record.owner_pid,
                record.source,
                places.mount_path(&record.nonce).display()
            ));
            take_record_away(places, calls, &base, &record, "its add process ended");
            continue;
        }
        if record.mount_id.is_none() {
            let parent: Option<File> = match open_standing_parent(&base, record.nonce.as_str()) {
                Ok(folder) => folder,
                Err(said) => {
                    warn(TAG, said.as_str());
                    continue;
                }
            };
            // What: only a proved absence of the mount allows the folder and record to go.
            // Why:  an unreadable mount number is not proof the mount is gone, and removing its folder while the mount stands keeps the snapshot busy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const mounted = try { mountIdOfPoint } catch { undefined };
            // if (mounted === undefined) continue; // wait for the next sweep
            // if (mounted === 0) { removeRecord(); removeDir(); continue; }
            // ```
            let recorded_mount_id: Option<u64> = match parent.as_ref() {
                None => Some(0),
                Some(held) => match open_mount_point(held) {
                    Ok(None) => Some(0),
                    Ok(Some(target)) => match calls.mount_id(&target) {
                        Ok(id) if id == base_id => Some(0),
                        Ok(id) => Some(id),
                        Err(said) => {
                            warn(TAG, said.as_str());
                            None
                        }
                    },
                    Err(said) => {
                        warn(TAG, said.as_str());
                        None
                    }
                },
            };
            let Some(mounted_id) = recorded_mount_id else {
                continue;
            };
            if mounted_id == 0 {
                let _ = remove_record(places, dataset);
                let _ = calls.remove_dir(&base, record.nonce.as_str());
                continue;
            }
            let mut updated: OriginSnapshotMountRecord = record.clone();
            updated.mount_id = Some(mounted_id);
            if let Err(said) = write_record(places, &updated) {
                warn(TAG, said.as_str());
                continue;
            }
            let receipt: CloneMountReceipt = CloneMountReceipt {
                dataset,
                operation: MountOperation::Mount,
                nonce: record.nonce.clone(),
                outcome: ReceiptOutcome::Done,
                mount: Some(ReceiptMountIdentity {
                    mount_id: mounted_id,
                    device: 0,
                    inode: 0,
                    source: record.source.clone(),
                    canonical_path: places.mount_path(&record.nonce).display().to_string(),
                }),
                failed_step: None,
                errno: None,
                said: None,
                boot: String::from(boot),
                time: String::from(time),
            };
            let _ = places.receipts.publish(&receipt);
            lines.push(format!(
                "origin-snapshot-mount: the handler was killed between mounting `{}` at {} and filing its receipt; the mount stands and the receipt was filed again",
                record.source,
                places.mount_path(&record.nonce).display()
            ));
            continue;
        }
        let receipt_missing: bool = match places.receipts.read(dataset) {
            Ok(Some(filed)) => filed.nonce != record.nonce,
            _ => true,
        };
        if receipt_missing {
            let mount_id: u64 = record.mount_id.unwrap_or(0);
            let receipt: CloneMountReceipt = CloneMountReceipt {
                dataset,
                operation: MountOperation::Mount,
                nonce: record.nonce.clone(),
                outcome: ReceiptOutcome::Done,
                mount: Some(ReceiptMountIdentity {
                    mount_id,
                    device: 0,
                    inode: 0,
                    source: record.source.clone(),
                    canonical_path: places.mount_path(&record.nonce).display().to_string(),
                }),
                failed_step: None,
                errno: None,
                said: None,
                boot: String::from(boot),
                time: String::from(time),
            };
            let _ = places.receipts.publish(&receipt);
            lines.push(format!(
                "origin-snapshot-mount: the receipt for `{}` at {} was missing and was filed again",
                record.source,
                places.mount_path(&record.nonce).display()
            ));
        }
    }
    return lines;
}

/// The lines `doctor` prints for every origin snapshot mount a record names.
pub(crate) fn origin_snapshot_mount_doctor_lines(
    places: &OriginSnapshotMountPlaces
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let records: PathBuf = places.records();
    if !records.exists() {
        return lines;
    }
    let entries = match std::fs::read_dir(records.as_path()) {
        Ok(entries) => entries,
        Err(error) => {
            return vec![format!(
                "zfs: origin-snapshot-mount: unknown: the record folder {} could not be listed ({error})",
                records.display()
            )];
        }
    };
    for entry in entries.flatten() {
        let Some(dataset) = DatasetGuid::parse(entry.file_name().to_string_lossy().as_ref()).ok()
        else {
            continue;
        };
        match read_record(places, dataset) {
            Ok(Some(record)) => {
                let standing: &str = if record.mount_id.is_some() {
                    "a snapshot mount stands"
                } else {
                    "a snapshot mount was requested and not recorded as complete"
                };
                let owner: &str = if owner_still_runs(record.owner_pid, record.owner_birth.as_str())
                {
                    "its add process still runs"
                } else {
                    "its add process no longer runs and the next sweep takes the mount away"
                };
                lines.push(format!(
                    "zfs: origin-snapshot-mount: finding: mount: {standing} for `{}` at {} (snapshot `{}`, nonce {}, account {}, {owner}); the next handler sweep reconciles it, or run `git monochromatic-git-policy-cli doctor` after that sweep",
                    record.clone,
                    places.mount_path(&record.nonce).display(),
                    record.source,
                    record.nonce.as_str(),
                    record.account
                ));
            }
            Ok(None) => {}
            Err(said) => lines.push(format!("zfs: origin-snapshot-mount: unknown: {said}")),
        }
    }
    return lines;
}
