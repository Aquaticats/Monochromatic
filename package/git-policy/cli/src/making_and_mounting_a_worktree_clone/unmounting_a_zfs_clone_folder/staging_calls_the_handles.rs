//! What:
//!  The kernel handles the staging calls name a folder by,
//!  the descriptor path a bind takes,
//!  and the two kernel files the calls read:
//!  this boot's identifier and this process's own mount namespace.
//! Why:
//!  The design forbids a path-based mount or unmount on the account's tree,
//!  so every call reaches its folder through a descriptor
//!  (`doc/planning/cli-git-zfs-staging-under-cache-design.md`,
//!  "The unmount call from staging").
//!  The kernel's own handle layout and the two `/proc` readings stand here,
//!  apart from the calls that use them,
//!  so an implementation of the trait is read for what it does rather than for
//!  how the kernel's structures are laid out.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const path = descriptorPath(folder); // /proc/self/fd/<n>
//! const boot = readText(BOOT_ID_PATH); // this boot's identifier
//! ```

use std::ffi::OsString;
use std::os::fd::AsRawFd;

/// The kernel file that names this boot.
pub const BOOT_ID_PATH: &str = "/proc/sys/kernel/random/boot_id";

/// This process's own mount namespace.
pub const MOUNT_NAMESPACE_PATH: &str = "/proc/self/ns/mnt";

/// What:
///  The kernel's `file_handle` with the bytes the kernel actually writes.
/// Why:
///  The `libc` crate declares `f_handle` as a zero-length array,
///  so the struct it declares is eight bytes and a call writing a 12-byte handle
///  writes past its end (undefined behaviour),
///  while the reopen then copies zero bytes.
///  This declaration carries the kernel's own 128-byte field and is cast to the
///  libc type only at the two calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours: FileHandle = { handleBytes: 128, handleType: 0, fHandle: new Uint8Array(128) };
/// ```
#[repr(C)]
pub(crate) struct FileHandle {
    /// The bytes the handle holds,
    /// and the buffer's size on entry.
    pub(crate) handle_bytes: libc::c_uint,
    /// The handle's type,
    /// which the kernel reports.
    pub(crate) handle_type: libc::c_int,
    /// The handle's bytes.
    pub(crate) f_handle: [libc::c_uchar;
        crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::staged_folder_record_text::MAXIMUM_HANDLE_BYTES],
}

/// The folder's name as the descriptor path a bind takes.
pub fn descriptor_path(file: &std::fs::File) -> OsString {
    return OsString::from(format!("/proc/self/fd/{}", file.as_raw_fd()));
}
