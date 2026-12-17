//! What:
//!  The release calls of the staging route:
//!  the bind of the staging folder,
//!  its propagation change,
//!  the move of the clone onto it,
//!  the descriptor unmount,
//!  the file-handle pair a later sweep reopens the folder with,
//!  and the reads that decide whether any of them may run.
//! Why:
//!  The design forbids a path-based mount or unmount on the account's tree,
//!  so every call here takes a descriptor or a `/proc/self/fd/<n>` string
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The unmount call from staging";
//!  the two `/proc` readings were accepted without veto).
//!  The kernel's own calls sit apart from the trait they keep and the words they refuse with,
//!  and the handles and the two `/proc` files they name stand in `staging_calls_the_handles`,
//!  so the `unsafe` of the route is read in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const bind = calls.bindTheFolder(folder, cache, name);
//! calls.makePrivate(bind); calls.moveClone(clone, bind); calls.unmountTop(bind);
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::{
    mount_id_of,
    observed_path,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MOUNTINFO_PATH,
    MountFacts,
    read_staging_mounts,
};
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCall;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_call_words::StagingCallRefusal;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staging_calls_contract::StagingCalls;
use std::ffi::{
    CString,
    OsStr,
};
use std::os::fd::{
    AsRawFd,
    FromRawFd,
    OwnedFd,
};
use std::path::PathBuf;

use super::staging_call_words::refused;
use super::staging_calls_the_handles::{
    BOOT_ID_PATH,
    FileHandle,
    mount_namespace_pair,
};

/// What:
///  The release calls:
///  the kernel's own.
/// Why:
///  Nothing here reads a path inside the account's tree except the
///  `/proc/self/fd` strings the accepted readings allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = new LiveStagingCalls();
/// ```
#[derive(Clone, Copy, Debug)]
pub struct LiveStagingCalls;

impl StagingCalls for LiveStagingCalls {
    fn bind_the_folder(
        &self,
        folder: &std::fs::File,
        cache: &std::fs::File,
        name: &OsStr,
    ) -> Result<std::fs::File, StagingCallRefusal> {
        let held: CString = CString::new(format!("/proc/self/fd/{}", folder.as_raw_fd()))
            .expect("no NUL in a descriptor path");
        // SAFETY: `held` outlives the call; a bind reads no data pointer and asks for no propagation change here.
        let bound: libc::c_int = unsafe {
            libc::mount(
                held.as_ptr(),
                held.as_ptr(),
                std::ptr::null(),
                libc::MS_BIND,
                std::ptr::null(),
            )
        };
        if bound != 0 {
            return Err(refused(StagingCall::Bind, std::io::Error::last_os_error()));
        }
        // The open by name follows the topmost mount, so a mount the account stacked after the bind would be taken for
        // the bind. The descriptor's own row says what it is: a bind of the folder (root not `/`) whose parent and source
        // are the cache's.
        let cache_id: u64 =
            mount_id_of(cache).map_err(|error| return refused(StagingCall::Bind, error))?;
        let opened: std::fs::File =
            crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_crossing_one_mount(cache, name)
                .map_err(|error| return refused(StagingCall::OpenBind, error))?;
        let opened_id: u64 =
            mount_id_of(&opened).map_err(|error| return refused(StagingCall::OpenBind, error))?;
        let table: Vec<MountFacts> = self.mount_table()?;
        let Some(cache_source) = table
            .iter()
            .find(|facts| return facts.mount_id == cache_id)
            .map(|facts| return facts.source.clone())
        else {
            return Err(StagingCallRefusal {
                call: StagingCall::MountTable,
                errno: libc::ENOENT,
                detail: format!("no row names the cache's mount {cache_id}"),
            });
        };
        let Some(row) = table
            .iter()
            .find(|facts| return facts.mount_id == opened_id)
        else {
            let _ = self.unmount_top(&opened);
            return Err(StagingCallRefusal {
                call: StagingCall::MountTable,
                errno: libc::ENOENT,
                detail: format!("no row names the opened mount {opened_id}"),
            });
        };
        // A private bind of the folder has its own mount id and the cache mount as parent.
        // Its root can name the staging folder within the cache filesystem.
        if opened_id == cache_id || row.parent_id != cache_id || row.source != cache_source {
            // The bind this call made is taken down again, so a folder left alone is left with no mount of ours.
            let _ = self.unmount_top(&opened);
            return Err(StagingCallRefusal {
                call: StagingCall::OpenBind,
                errno: libc::EBUSY,
                detail: format!(
                    "the topmost mount at the folder is {opened_id}, whose parent is {} and source `{}`; the bind of the cache folder is the cache's own child with a root under it",
                    row.parent_id, row.source
                ),
            });
        }
        return Ok(opened);
    }

    fn make_private(
        &self,
        bind: &std::fs::File,
    ) -> Result<(), StagingCallRefusal> {
        let attributes: libc::mount_attr = libc::mount_attr {
            attr_set: 0,
            attr_clr: 0,
            propagation: libc::MS_PRIVATE as u64,
            userns_fd: 0,
        };
        let empty: CString = CString::new("").expect("no NUL in an empty path");
        // SAFETY: the descriptor is the caller's, the structure outlives the call, and `AT_EMPTY_PATH` reads the empty string.
        let set: libc::c_int = unsafe {
            libc::syscall(
                libc::SYS_mount_setattr,
                bind.as_raw_fd(),
                empty.as_ptr(),
                libc::AT_EMPTY_PATH,
                (&attributes as *const libc::mount_attr).cast::<libc::c_void>(),
                std::mem::size_of::<libc::mount_attr>(),
            ) as libc::c_int
        };
        return if set == 0 {
            Ok(())
        } else {
            Err(refused(
                StagingCall::MakePrivate,
                std::io::Error::last_os_error(),
            ))
        };
    }

    fn move_clone(
        &self,
        clone: &std::fs::File,
        bind: &std::fs::File,
    ) -> Result<(), StagingCallRefusal> {
        let empty: CString = CString::new("").expect("no NUL in an empty path");
        // SAFETY: both descriptors are the caller's, and the two empty paths are the NUL-terminated strings the flags read.
        let moved: libc::c_int = unsafe {
            libc::syscall(
                libc::SYS_move_mount,
                clone.as_raw_fd(),
                empty.as_ptr(),
                bind.as_raw_fd(),
                empty.as_ptr(),
                libc::MOVE_MOUNT_F_EMPTY_PATH | libc::MOVE_MOUNT_T_EMPTY_PATH,
            ) as libc::c_int
        };
        return if moved == 0 {
            Ok(())
        } else {
            Err(refused(StagingCall::Move, std::io::Error::last_os_error()))
        };
    }

    fn unmount_top(
        &self,
        held: &std::fs::File,
    ) -> Result<(), StagingCallRefusal> {
        let named: CString = CString::new(format!("/proc/self/fd/{}", held.as_raw_fd()))
            .expect("no NUL in a descriptor path");
        // SAFETY: `named` outlives the call, and no flag asks for force or lazy detach.
        let taken: libc::c_int = unsafe { libc::umount2(named.as_ptr(), 0) };
        return if taken == 0 {
            Ok(())
        } else {
            Err(refused(
                StagingCall::Unmount,
                std::io::Error::last_os_error(),
            ))
        };
    }

    fn unmount_at_slot(
        &self,
        parent: &std::fs::File,
        slot: &str,
    ) -> Result<(), StagingCallRefusal> {
        let named: CString = CString::new(format!(
            "/proc/self/fd/{}/{}",
            parent.as_raw_fd(),
            slot
        ))
        .map_err(|_nul| {
            return StagingCallRefusal {
                call: StagingCall::Unmount,
                errno: libc::EINVAL,
                detail: String::from("the slot's name holds a NUL"),
            };
        })?;
        // SAFETY: `named` outlives the call, and no flag asks for force or lazy detach.
        let taken: libc::c_int = unsafe { libc::umount2(named.as_ptr(), 0) };
        return if taken == 0 {
            Ok(())
        } else {
            Err(refused(
                StagingCall::Unmount,
                std::io::Error::last_os_error(),
            ))
        };
    }

    fn name_handle(
        &self,
        folder: &std::fs::File,
    ) -> Result<(i32, Vec<u8>), StagingCallRefusal> {
        let mut handle: FileHandle = FileHandle {
            handle_bytes:
                crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::MAXIMUM_HANDLE_BYTES
                    as u32,
            handle_type: 0,
            f_handle: [0;
                crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::MAXIMUM_HANDLE_BYTES],
        };
        let mut mount_id: libc::c_int = 0;
        let empty: CString = CString::new("").expect("no NUL in an empty path");
        // SAFETY: `handle` is a live buffer of the size it declares, `mount_id` is this call's own, and the empty path outlives the call; the cast is to the libc type the call takes, whose zero-length array is not the buffer.
        let named: libc::c_int = unsafe {
            libc::name_to_handle_at(
                folder.as_raw_fd(),
                empty.as_ptr(),
                (&mut handle as *mut FileHandle).cast::<libc::file_handle>(),
                &mut mount_id,
                libc::AT_EMPTY_PATH,
            )
        };
        if named != 0 {
            return Err(refused(
                StagingCall::NameHandle,
                std::io::Error::last_os_error(),
            ));
        }
        let bytes: usize = usize::try_from(handle.handle_bytes)
            .unwrap_or(0)
            .min(crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::MAXIMUM_HANDLE_BYTES);
        return Ok((handle.handle_type, handle.f_handle[..bytes].to_vec()));
    }

    fn open_from_handle(
        &self,
        cache: &std::fs::File,
        handle_type: i32,
        handle: &[u8],
    ) -> Result<std::fs::File, StagingCallRefusal> {
        if handle.len()
            > crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::MAXIMUM_HANDLE_BYTES
        {
            return Err(StagingCallRefusal {
                call: StagingCall::OpenHandle,
                errno: libc::EINVAL,
                detail: String::from("the handle is longer than the kernel's"),
            });
        }
        let mut owned: FileHandle = FileHandle {
            handle_bytes: u32::try_from(handle.len()).unwrap_or(0),
            handle_type,
            f_handle: [0;
                crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::MAXIMUM_HANDLE_BYTES],
        };
        owned.f_handle[..handle.len()].copy_from_slice(handle);
        // SAFETY: `owned` is a live handle of the size it declares, and the descriptor is the caller's cache mount; the cast is to the libc type the call takes.
        let opened: libc::c_int = unsafe {
            libc::open_by_handle_at(
                cache.as_raw_fd(),
                (&mut owned as *mut FileHandle).cast::<libc::file_handle>(),
                libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC,
            )
        };
        if opened < 0 {
            return Err(refused(
                StagingCall::OpenHandle,
                std::io::Error::last_os_error(),
            ));
        }
        // SAFETY: the call answered a descriptor this process owns, and it is owned exactly once.
        return Ok(std::fs::File::from(unsafe { OwnedFd::from_raw_fd(opened) }));
    }

    fn open_by_name(
        &self,
        cache: &std::fs::File,
        name: &OsStr,
    ) -> Result<std::fs::File, StagingCallRefusal> {
        return crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_crossing_one_mount(cache, name)
            .map_err(|error| return refused(StagingCall::OpenBind, error));
    }

    fn mount_id(
        &self,
        file: &std::fs::File,
    ) -> Result<u64, StagingCallRefusal> {
        return mount_id_of(file).map_err(|error| return refused(StagingCall::MountId, error));
    }

    fn observed_path(
        &self,
        file: &std::fs::File,
    ) -> Result<PathBuf, StagingCallRefusal> {
        return observed_path(file).map_err(|error| return refused(StagingCall::MountId, error));
    }

    fn mount_facts(
        &self,
        mount_id: u64,
    ) -> Result<MountFacts, StagingCallRefusal> {
        let table: Vec<MountFacts> = self.mount_table()?;
        for facts in table {
            if facts.mount_id == mount_id {
                return Ok(facts);
            }
        }
        return Err(StagingCallRefusal {
            call: StagingCall::MountTable,
            errno: libc::ENOENT,
            detail: format!("mount {mount_id} is not on this process's table at {MOUNTINFO_PATH}"),
        });
    }

    fn mount_table(&self) -> Result<Vec<MountFacts>, StagingCallRefusal> {
        return read_staging_mounts(std::path::Path::new(MOUNTINFO_PATH))
            .map_err(|error| return refused(StagingCall::MountTable, error));
    }

    fn namespace_pair(&self) -> Result<(u64, u64), StagingCallRefusal> {
        return mount_namespace_pair()
            .map_err(|error| return refused(StagingCall::Namespace, error));
    }

    fn boot(&self) -> Result<String, StagingCallRefusal> {
        let text: String = std::fs::read_to_string(BOOT_ID_PATH)
            .map_err(|error| return refused(StagingCall::Boot, error))?;
        return Ok(String::from(text.trim()));
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "staging_calls_tests.rs"]
mod tests;
