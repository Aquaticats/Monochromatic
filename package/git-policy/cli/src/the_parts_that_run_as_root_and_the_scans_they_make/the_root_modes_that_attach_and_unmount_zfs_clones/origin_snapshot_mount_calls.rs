//! What:
//!  The kernel mount calls an origin snapshot mount makes.
//! Why:
//!  The release calls and the trait controls answer stand apart from the handler's decisions.

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::mount_id_of;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::handle_path;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_walk_chain::open_directory_at_a_mount;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attach_the_clone::attach_with_attributes;
use std::ffi::OsStr;
use std::fs::File;
use std::os::fd::AsRawFd;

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
    /// Unmount the very mount with `expected_mount_id` below the held folder,
    /// never following a link.
    /// Answers whether such a mount stood:
    /// `false` means it is already gone.
    fn unmount(
        &self,
        parent: &File,
        name: &str,
        expected_mount_id: u64,
    ) -> Result<bool, (i32, String)>;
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

/// Open one entry of `parent` as a handle that does not follow a link.
fn open_entry_without_following(
    parent: &File,
    name: &str,
) -> std::io::Result<File> {
    let opened = match rustix::fs::openat(
        parent,
        OsStr::new(name),
        rustix::fs::OFlags::PATH | rustix::fs::OFlags::NOFOLLOW | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    ) {
        Ok(fd) => fd,
        Err(error) => return Err(std::io::Error::from_raw_os_error(error.raw_os_error())),
    };
    return Ok(File::from(opened));
}

/// The entry of `parent` whose handle is on the mount `expected_mount_id`.
/// Why:
///  The name the record was written with can be renamed by a writer of the parent folder,
///  so the mount is found by the kernel's number for it and never by following a link at the name.
fn entry_on_the_mount(
    parent: &File,
    preferred: &str,
    expected_mount_id: u64,
) -> Result<Option<String>, String> {
    let preferred_handle: Option<File> = match open_entry_without_following(parent, preferred) {
        Ok(handle) => Some(handle),
        Err(error) if error.raw_os_error() == Some(libc::ENOENT) => None,
        Err(error) => {
            return Err(format!(
                "the entry `{preferred}` could not be opened without a link ({error})"
            ));
        }
    };
    if let Some(handle) = preferred_handle.as_ref()
        && mount_id_of(handle).map_err(io_error_text)? == expected_mount_id
    {
        return Ok(Some(String::from(preferred)));
    }
    let listed = match std::fs::read_dir(handle_path(parent)) {
        Ok(listed) => listed,
        Err(error) => {
            return Err(format!(
                "the private snapshot folder could not be listed ({error})"
            ));
        }
    };
    for entry in listed.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name == preferred {
            continue;
        }
        let Ok(handle) = open_entry_without_following(parent, name.as_str()) else {
            continue;
        };
        let Ok(id) = mount_id_of(&handle) else {
            continue;
        };
        if id == expected_mount_id {
            return Ok(Some(name));
        }
    }
    return Ok(None);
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
        expected_mount_id: u64,
    ) -> Result<bool, (i32, String)> {
        // What: the umount2 target is the one entry whose handle is on the recorded mount id, with UMOUNT_NOFOLLOW.
        // Why:  umount2(2) dereferences a symbolic link in its target unless UMOUNT_NOFOLLOW is passed, so without the
        //  flag a link planted at the mount point lets a caller unmount another filesystem. Reading the mount id of the
        //  handle that was opened without following a link proves the target is the recorded mount before the call.
        let entry: String = match entry_on_the_mount(parent, name, expected_mount_id) {
            Ok(Some(found)) => found,
            Ok(None) => return Ok(false),
            Err(said) => return Err((libc::EINVAL, said)),
        };
        let handle: File = match open_entry_without_following(parent, entry.as_str()) {
            Ok(handle) => handle,
            Err(error) => {
                return Err((
                    error.raw_os_error().unwrap_or(0),
                    format!(
                        "the mount entry `{entry}` could not be opened without a link ({error})"
                    ),
                ));
            }
        };
        let now: u64 = match mount_id_of(&handle) {
            Ok(id) => id,
            Err(error) => return Err((libc::EINVAL, error.to_string())),
        };
        if now != expected_mount_id {
            return Ok(false);
        }
        drop(handle);
        let named: std::ffi::CString =
            std::ffi::CString::new(format!("/proc/self/fd/{}/{}", parent.as_raw_fd(), entry))
                .expect("no NUL in the mount path");
        let taken: libc::c_int = unsafe { libc::umount2(named.as_ptr(), libc::UMOUNT_NOFOLLOW) };
        if taken == 0 {
            return Ok(true);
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
        return mount_id_of(folder).map_err(io_error_text);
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
        let base_id: u64 = mount_id_of(base).map_err(io_error_text)?;
        // What: no entry inside may be on another mount, and every entry goes before the folder.
        // Why:  removing a folder while a mount stands hides the mount from later unmount paths and keeps the origin snapshot busy;
        //  the folder is root's after the exchange repair, so an entry a rename left is still ours to remove once nothing is mounted there.
        let listed = match std::fs::read_dir(handle_path(&parent)) {
            Ok(listed) => listed,
            Err(error) => return Err(error.to_string()),
        };
        let mut names: Vec<String> = Vec::new();
        for entry in listed.flatten() {
            let listed_name: String = entry.file_name().to_string_lossy().into_owned();
            let handle: File = match open_entry_without_following(&parent, listed_name.as_str()) {
                Ok(handle) => handle,
                Err(error) if error.raw_os_error() == Some(libc::ENOENT) => continue,
                Err(error) => return Err(error.to_string()),
            };
            let point_id: u64 = mount_id_of(&handle).map_err(io_error_text)?;
            if point_id != base_id {
                return Err(format!(
                    "the snapshot mount in `{listed_name}` still stands as mount {point_id}, so its folder stays"
                ));
            }
            names.push(listed_name);
        }
        for entry_name in names {
            let handle: File = match open_entry_without_following(&parent, entry_name.as_str()) {
                Ok(handle) => handle,
                Err(error) if error.raw_os_error() == Some(libc::ENOENT) => continue,
                Err(error) => return Err(error.to_string()),
            };
            let is_dir: bool = handle
                .metadata()
                .map_err(io_error_text)?
                .file_type()
                .is_dir();
            let flags = if is_dir {
                rustix::fs::AtFlags::REMOVEDIR
            } else {
                rustix::fs::AtFlags::empty()
            };
            match rustix::fs::unlinkat(&parent, OsStr::new(entry_name.as_str()), flags) {
                Ok(()) => {}
                Err(error) if error.raw_os_error() == libc::ENOENT => {}
                Err(error) => return Err(error.to_string()),
            }
        }
        return match rustix::fs::unlinkat(base, OsStr::new(name), rustix::fs::AtFlags::REMOVEDIR) {
            Ok(()) => Ok(()),
            Err(error) => Err(error.to_string()),
        };
    }
}
