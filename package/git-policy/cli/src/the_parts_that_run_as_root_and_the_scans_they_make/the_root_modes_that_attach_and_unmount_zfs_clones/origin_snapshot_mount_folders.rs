//! What:
//!  The root-owned folders and paths an origin snapshot mount uses.
//! Why:
//!  They prepare the base and private folders and prove no path or mount stands where it may not,
//!  so the handler reads them from one file.

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_walk_chain::open_directory_at_a_mount;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::root_owned_directory::make_and_prove;
use monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity;
use std::ffi::OsStr;
use std::fs::File;
use std::path::Path;
use std::path::PathBuf;
use std::os::unix::fs::MetadataExt;
use super::origin_snapshot_mount_places::MOUNT_POINT_NAME;
use super::origin_snapshot_mount_places::BASE_MODE;
use super::origin_snapshot_mount_places::RECORDS_FOLDER_MODE;
use super::origin_snapshot_mount_places::MOUNT_FOLDER_MODE;
use super::origin_snapshot_mount_places::OriginSnapshotMountPlaces;

/// Make and prove the folders and return the base folder's descriptor.
pub(super) fn prepare_base(places: &OriginSnapshotMountPlaces) -> Result<File, String> {
    if let Err(refusal) = make_and_prove(places.base.as_path(), places.root_owner, BASE_MODE) {
        return Err(format!(
            "the origin snapshot mount base folder {} cannot be used ({refusal:?})",
            places.base.display()
        ));
    }
    let records: PathBuf = places.records();
    if let Err(refusal) = make_and_prove(records.as_path(), places.root_owner, RECORDS_FOLDER_MODE)
    {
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
pub(super) fn path_on_or_below(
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

/// Create the private folder under the held base folder,
/// owned by root with traverse permission for others.
pub(super) fn make_private_folder(
    base: &File,
    name: &str,
) -> Result<File, String> {
    if let Err(error) = rustix::fs::mkdirat(
        base,
        OsStr::new(name),
        rustix::fs::Mode::from_bits_truncate(MOUNT_FOLDER_MODE),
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
    if let Err(error) = rustix::fs::fchmod(
        &folder,
        rustix::fs::Mode::from_bits_truncate(MOUNT_FOLDER_MODE),
    ) {
        return Err(format!(
            "the private snapshot folder `{name}` could not be made private ({error})"
        ));
    }
    // What: the private folder stays root's; the account only traverses it to reach the mounted snapshot.
    // Why:  an account-owned folder lets the account rename or replace the mount point under a standing mount, so root would unmount another filesystem or lose its own mount.
    let facts: std::fs::Metadata = match folder.metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            return Err(format!(
                "the private snapshot folder `{name}` could not be read back ({error})"
            ));
        }
    };
    let base_owner: u32 = base
        .metadata()
        .map_err(|error| return error.to_string())?
        .uid();
    if facts.uid() != base_owner || facts.mode() & 0o7777 != MOUNT_FOLDER_MODE {
        return Err(format!(
            "the private snapshot folder `{name}` is owner {} mode {:04o}, not owner {base_owner} mode {MOUNT_FOLDER_MODE:04o}",
            facts.uid(),
            facts.mode() & 0o7777
        ));
    }
    if let Err(error) = rustix::fs::mkdirat(
        &folder,
        OsStr::new(MOUNT_POINT_NAME),
        rustix::fs::Mode::from_bits_truncate(MOUNT_FOLDER_MODE),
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
pub(super) fn open_standing_parent(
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

pub(super) fn open_mount_point(parent: &File) -> Result<Option<File>, String> {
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
