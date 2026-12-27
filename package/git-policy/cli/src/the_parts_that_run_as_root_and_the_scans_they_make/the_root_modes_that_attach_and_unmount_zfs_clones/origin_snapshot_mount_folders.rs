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
use std::os::fd::AsRawFd;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::path::PathBuf;
use super::origin_snapshot_mount_places::MOUNT_POINT_NAME;
use super::origin_snapshot_mount_places::BASE_MODE;
use super::origin_snapshot_mount_places::RECORDS_FOLDER_MODE;
use super::origin_snapshot_mount_places::MOUNT_FOLDER_MODE;
use super::origin_snapshot_mount_places::OriginSnapshotMountPlaces;

/// What:
///  The refusal text when an entry's owner cannot be read.
/// Why:
///  `Result::map_err` takes a named function for the error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ownerReadError = (error: Error) => `the entry's owner cannot be read (${error})`;
/// ```
fn owner_read_error(error: std::io::Error) -> String {
    return format!("the entry's owner cannot be read ({error})");
}

/// What:
///  The text of an input/output error.
/// Why:
///  `Result::map_err` takes a named function for the error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ioErrorText = (error: Error) => error.message;
/// ```
fn io_error_text(error: std::io::Error) -> String {
    return error.to_string();
}

/// Give one account a named-user POSIX ACL entry on a root-owned entry,
/// so several accounts sharing one primary group never gain access through group bits.
///
/// # Errors
/// The entry's owner cannot be read or the ACL cannot be set.
pub(super) fn grant_account_access(
    file: &File,
    owner_permissions: u16,
    account: u32,
    account_permissions: u16,
) -> Result<(), String> {
    let owner: u32 = file.metadata().map_err(owner_read_error)?.uid();
    // A control runs as one account and owns its fixture, so the owner already holds the permissions.
    if account == 0 || account == owner || account == unsafe { libc::geteuid() } {
        return Ok(());
    }
    // POSIX ACL xattr: version 2, then USER_OBJ, USER, GROUP_OBJ, MASK and OTHER entries in native little-endian order.
    const USER_OBJ: u16 = 0x01;
    const USER: u16 = 0x02;
    const GROUP_OBJ: u16 = 0x04;
    const MASK: u16 = 0x10;
    const OTHER: u16 = 0x20;
    let mut bytes: Vec<u8> = Vec::with_capacity(28);
    bytes.extend_from_slice(&2u32.to_le_bytes());
    for (tag, permissions, id) in [
        (USER_OBJ, owner_permissions, u32::MAX),
        (USER, account_permissions, account),
        (GROUP_OBJ, 0, u32::MAX),
        (MASK, account_permissions, u32::MAX),
        (OTHER, 0, u32::MAX),
    ] {
        bytes.extend_from_slice(&tag.to_le_bytes());
        bytes.extend_from_slice(&permissions.to_le_bytes());
        bytes.extend_from_slice(&id.to_le_bytes());
    }
    let name: &[u8] = b"system.posix_acl_access\0";
    let set: libc::c_int = unsafe {
        libc::fsetxattr(
            file.as_raw_fd(),
            name.as_ptr() as *const libc::c_char,
            bytes.as_ptr() as *const libc::c_void,
            bytes.len(),
            0,
        )
    };
    if set != 0 {
        return Err(format!(
            "the account's ACL entry could not be set ({})",
            std::io::Error::last_os_error()
        ));
    }
    return Ok(());
}

/// Make and prove the folders and return the base folder's descriptor.
/// `account` gets access to the record folder through its own ACL entry when named.
pub(crate) fn prepare_base(
    places: &OriginSnapshotMountPlaces,
    account: Option<u32>,
) -> Result<File, String> {
    if let Err(refusal) = make_and_prove(places.base.as_path(), places.root_owner, BASE_MODE) {
        return Err(format!(
            "the origin snapshot mount base folder {} cannot be made: {}. When this program runs under an AppArmor profile such as `zed`, check its local rules under /etc/apparmor.d/local/ as one thing that can refuse a root write",
            places.base.display(),
            refusal.message()
        ));
    }
    let records: PathBuf = places.records();
    if let Err(refusal) = make_and_prove(records.as_path(), places.root_owner, RECORDS_FOLDER_MODE)
    {
        return Err(format!(
            "the origin snapshot mount record folder {} cannot be made: {}. When this program runs under an AppArmor profile such as `zed`, check its local rules under /etc/apparmor.d/local/ as one thing that can refuse a root write",
            records.display(),
            refusal.message()
        ));
    }
    if let Err(refusal) = places.receipts.prepare() {
        return Err(format!(
            "the origin snapshot mount receipt folder {} cannot be made: {}. When this program runs under an AppArmor profile such as `zed`, check its local rules under /etc/apparmor.d/local/ as one thing that can refuse a root write",
            places.receipts.directory().display(),
            refusal.message()
        ));
    }
    let base: File = match open_root(places.base.as_path()) {
        Ok(base) => base,
        Err(error) => {
            return Err(format!(
                "the origin snapshot mount base folder {} cannot be opened without a link ({error})",
                places.base.display()
            ));
        }
    };
    if let Some(wanted_account) = account {
        let opened = match rustix::fs::openat(
            &base,
            OsStr::new("records"),
            rustix::fs::OFlags::RDONLY
                | rustix::fs::OFlags::DIRECTORY
                | rustix::fs::OFlags::NOFOLLOW
                | rustix::fs::OFlags::CLOEXEC,
            rustix::fs::Mode::empty(),
        ) {
            Ok(opened) => opened,
            Err(error) => {
                return Err(format!(
                    "the origin snapshot mount record folder {} cannot be opened without a link ({error})",
                    records.display()
                ));
            }
        };
        let records_folder: File = File::from(opened);
        grant_account_access(&records_folder, 0o7, wanted_account, 0o5)?;
    }
    return Ok(base);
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
    let real_candidate: PathBuf = match std::fs::canonicalize(candidate) {
        Ok(real) => real,
        Err(_) => candidate.to_path_buf(),
    };
    let real_folder: PathBuf = match std::fs::canonicalize(folder) {
        Ok(real) => real,
        Err(_) => folder.to_path_buf(),
    };
    return real_candidate == real_folder
        || real_candidate.starts_with(&real_folder)
        || real_folder.starts_with(&real_candidate);
}

/// Create the private folder under the held base folder,
/// owned by root with traverse permission for others.
pub(super) fn make_private_folder(
    base: &File,
    name: &str,
    account: u32,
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
    let base_owner: u32 = base.metadata().map_err(io_error_text)?.uid();
    if facts.uid() != base_owner || facts.mode() & 0o7777 != MOUNT_FOLDER_MODE {
        return Err(format!(
            "the private snapshot folder `{name}` is owner {} mode {:04o}, not owner {base_owner} mode {MOUNT_FOLDER_MODE:04o}",
            facts.uid(),
            facts.mode() & 0o7777
        ));
    }
    grant_account_access(&folder, 0o7, account, 0o1)?;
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
    if let Err(error) = rustix::fs::fchmod(
        &mount_point,
        rustix::fs::Mode::from_bits_truncate(MOUNT_FOLDER_MODE),
    ) {
        return Err(format!(
            "the mount point `{MOUNT_POINT_NAME}` in the private snapshot folder `{name}` could not be made private ({error})"
        ));
    }
    grant_account_access(&mount_point, 0o7, account, 0o1)?;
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
