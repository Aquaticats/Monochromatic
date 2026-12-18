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

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
use std::ffi::OsString;
use std::os::fd::AsRawFd;

/// The kernel file that names this boot.
pub const BOOT_ID_PATH: &str = "/proc/sys/kernel/random/boot_id";

/// How many bytes the kernel's boot id occupies,
/// as `/proc/sys/kernel/random/boot_id` prints it:
/// eight,
/// four,
/// four,
/// four and twelve hexadecimal digits with four dashes.
pub(crate) const BOOT_ID_BYTES: usize = 36;

/// What:
///  Whether a text is the kernel's boot id.
/// Why:
///  The value carries the boot so a handler on another boot declines a request
///  whose numbers mean other processes there;
///  a text of the wrong shape is not the kernel's answer and proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/.test(text)
/// ```
pub(crate) fn is_boot_id(text: &str) -> bool {
    if text.len() != BOOT_ID_BYTES {
        return false;
    }
    let dashes: [usize; 4] = [8, 13, 18, 23];
    for (index, byte) in text.bytes().enumerate() {
        let dashed: bool = dashes.contains(&index);
        if dashed {
            if byte != b'-' {
                return false;
            }
            continue;
        }
        let hexadecimal: bool = byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
        if !hexadecimal {
            return false;
        }
    }
    return true;
}

/// This process's own mount namespace.
pub const MOUNT_NAMESPACE_PATH: &str = "/proc/self/ns/mnt";

/// What:
///  The kernel's `file_handle` with the bytes the kernel actually writes.
/// Why:
///  The `libc` crate declares `f_handle` as a zero-length array,
///  so the struct it declares is eight bytes and a call writing a 12-byte handle
///  writes past its end (undefined behaviour),
///  while the reopen then copies zero bytes.
///  This declaration carries the kernel's own 128-byte field and is cast to the libc type only at the two calls.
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

/// What:
///  The device and inode of the mount namespace this thread holds.
/// Why:
///  The boot record uses the same pair as statting `/proc/self/ns/mnt`.
///  AppArmor can refuse that stat because the namespace has no path under the process's root.
///  Both kernel reads here refer to one held namespace.
/// Gotcha:
///  The namespace filesystem uses Linux's `simple_statfs`,
///  whose file system ID is the encoded device number.
///  Other filesystems make no such promise.
///  The mount ID in `fdinfo` names a mount of nsfs and is not the inode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = openPath('/proc/self/ns/mnt');
/// return [checkedNamespaceDevice(held), descriptorInode(held)];
/// ```
pub(super) fn mount_namespace_pair() -> std::io::Result<(u64, u64)> {
    let held = rustix::fs::open(
        MOUNT_NAMESPACE_PATH,
        rustix::fs::OFlags::PATH | rustix::fs::OFlags::CLOEXEC,
        rustix::fs::Mode::empty(),
    )?;
    let device: u64 = namespace_device(&held)?;
    let path = std::path::Path::new("/proc/self/fdinfo").join(held.as_raw_fd().to_string());
    let details: String = read_plain_text(&path)?;
    let inode: u64 = descriptor_inode(&details)?;
    return Ok((device, inode));
}

/// Refuse ordinary files and unavailable identities before recording a mount.
fn namespace_device(held: &std::os::fd::OwnedFd) -> std::io::Result<u64> {
    let kind = rustix::fs::fstatfs(held)?.f_type;
    if i128::from(kind) != i128::from(libc::NSFS_MAGIC) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "the mount namespace descriptor is outside the namespace filesystem",
        ));
    }
    let device: u64 = rustix::fs::fstatvfs(held)?.f_fsid;
    if device == 0 {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "the namespace filesystem supplied no device number",
        ));
    }
    return Ok(device);
}

/// Accept exactly one nonzero inode from the kernel's descriptor report.
fn descriptor_inode(details: &str) -> std::io::Result<u64> {
    let mut fields: Vec<&str> = Vec::new();
    for line in details.lines() {
        if let Some(field) = line.strip_prefix("ino:") {
            fields.push(field);
        }
    }
    let inode = match fields.first() {
        Some(field) => field.trim().parse::<std::num::NonZeroU64>().ok(),
        None => None,
    };
    if let Some(number) = inode
        && fields.len() == 1
    {
        return Ok(number.get());
    }
    return Err(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        "the mount namespace descriptor must report one nonzero inode",
    ));
}

#[cfg(test)]
#[path = "staging_mount_namespace_tests.rs"]
mod namespace_tests;
