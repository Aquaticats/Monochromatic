//! What:
//!  The release calls of the staging route:
//!  the descriptor unmount,
//!  the clone's unmount at its slot,
//!  the file-handle pair a later sweep reopens the folder with,
//!  and the reads that decide whether any of them may run.
//! Why:
//!  The design forbids a path-based mount or unmount on the account's tree,
//!  so every call here takes a descriptor or a `/proc/self/fd/<n>` string
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The unmount call from staging";
//!  `doc/planning/cli-git-zfs-removal-unmounts-at-the-slot-design.md`;
//!  the two `/proc` readings were accepted without veto).
//!  The kernel's own calls sit apart from the trait they keep and the words they refuse with,
//!  and the handles and the two `/proc` files they name stand in `staging_calls_the_handles`,
//!  so the `unsafe` of the route is read in one file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! calls.unmountTop(bind); calls.unmountAtSlot(parent, slot);
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_mount_facts::{
    mount_id_of,
    observed_path,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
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

use super::staging_call_words::{
    refused,
    refused_io,
    slot_descriptor_path,
};
use super::staging_calls_the_handles::FileHandle;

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
        let named: CString = slot_descriptor_path(parent, slot)?;
        // The last component is the account's slot name, so the kernel follows a symbolic link there
        // unless `UMOUNT_NOFOLLOW` is passed; with the flag a link at the slot stays in place and
        // `umount2` answers `EINVAL` because the link is not a mount root (`fs/namespace.c`).
        // SAFETY: `named` outlives the call, and no flag asks for force or lazy detach.
        let taken: libc::c_int = unsafe { libc::umount2(named.as_ptr(), libc::UMOUNT_NOFOLLOW) };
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
        return refused_io(
            StagingCall::OpenBind,
            crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_directory_crossing_one_mount(cache, name),
        );
    }

    fn mount_id(
        &self,
        file: &std::fs::File,
    ) -> Result<u64, StagingCallRefusal> {
        return refused_io(StagingCall::MountId, mount_id_of(file));
    }

    fn observed_path(
        &self,
        file: &std::fs::File,
    ) -> Result<PathBuf, StagingCallRefusal> {
        return refused_io(StagingCall::MountId, observed_path(file));
    }

    fn mount_facts(
        &self,
        mount_id: u64,
    ) -> Result<MountFacts, StagingCallRefusal> {
        return super::staging_calls_readings::mount_facts_of(mount_id);
    }

    fn mount_table(&self) -> Result<Vec<MountFacts>, StagingCallRefusal> {
        return super::staging_calls_readings::mount_table_of();
    }

    fn namespace_pair(&self) -> Result<(u64, u64), StagingCallRefusal> {
        return super::staging_calls_readings::namespace_pair_of();
    }

    fn boot(&self) -> Result<String, StagingCallRefusal> {
        return super::staging_calls_readings::boot_of();
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "staging_calls_tests.rs"]
mod tests;
