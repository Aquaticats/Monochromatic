//! What:
//!  The kernel mount calls an origin snapshot mount makes.
//! Why:
//!  The release calls and the trait controls answer stand apart from the handler's decisions.

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::mount_id_of;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_walk_chain::open_directory_at_a_mount;
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::attach_the_clone::attach_with_attributes;
use std::ffi::OsStr;
use std::fs::File;
use std::os::fd::AsRawFd;
use super::origin_snapshot_mount_places::MOUNT_POINT_NAME;
use super::origin_snapshot_mount_folders::open_mount_point;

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
