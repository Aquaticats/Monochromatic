//! Reads the btrfs subvolume read-only flag of a folder.
//!
//! What:
//! the ioctl request that returns one subvolume's flags,
//! the upward walk to the subvolume's top folder,
//! and the read of the read-only bit.
//! Why:
//! a read-only snapshot showed no mount or device read-only flag on Linux,
//! so only the subvolume's own flag tells it apart.

/// Import a borrowed read-only path.
/// What:
///     `&Path` is a borrowed view of a filesystem path (siblings:
/// `PathBuf`,
/// which owns the name,
/// and `String`,
/// which cannot hold arbitrary file names).
/// Why:
/// the probe walks the caller's folder path without taking ownership of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // paths are strings in TypeScript
/// ```
use std::path::Path;

/// Import the method that gives an open file its integer descriptor.
/// What:
///     `AsRawFd` is the trait whose `as_raw_fd` returns the descriptor number (siblings:
/// `AsFd`,
/// which borrows a typed descriptor instead of a raw number).
/// Why:
/// the ioctl takes a raw file descriptor,
/// not a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no built-in raw descriptor or ioctl call
/// ```
use std::os::fd::AsRawFd;

/// Import the method that reads a folder's inode number.
/// What:
///     `MetadataExt` is the Unix extension trait that adds `ino` to `std::fs::Metadata` (siblings:
/// `std::fs::Metadata`,
/// which only carries the cross-platform fields).
/// Why:
/// the top folder of a btrfs subvolume is recognized by its fixed inode number,
/// which the cross-platform metadata type does not expose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's Stats expose ino without a separate import
/// ```
use std::os::unix::fs::MetadataExt;

/// What:
/// `BTRFS_SUBVOL_RDONLY` is the btrfs subvolume flag bit that says it is read-only.
/// Why:
/// a read-only snapshot shows no mount or device read-only flag on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BTRFS_SUBVOL_RDONLY = 1 << 1;
/// ```
const BTRFS_SUBVOL_RDONLY: u64 = 1 << 1;

/// What:
/// `BTRFS_IOC_SUBVOL_GETFLAGS` is the ioctl request number that reads a subvolume's flags.
/// Why:
/// Linux has no file or `/proc` entry that exposes the btrfs subvolume read-only bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BTRFS_IOC_SUBVOL_GETFLAGS = (2 << 30) | (8 << 16) | (0x94 << 8) | 25;
/// ```
const BTRFS_IOC_SUBVOL_GETFLAGS: libc::Ioctl = libc::_IOR::<u64>(BTRFS_IOCTL_MAGIC, 25);

/// What:
/// `BTRFS_IOCTL_MAGIC` is the number btrfs puts into each of its requests (`linux/btrfs.h`).
/// Why:
/// building the request from its parts keeps a mistyped number from asking for something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BTRFS_IOCTL_MAGIC = 0x94;
/// ```
const BTRFS_IOCTL_MAGIC: u32 = 0x94;

/// What:
/// `BTRFS_SUBVOLUME_ROOT_INODE` is the inode number of the top folder of every btrfs subvolume.
/// Why:
/// only that folder answers the question for the flags,
/// and a music folder usually lies further down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BTRFS_SUBVOLUME_ROOT_INODE = 256;
/// ```
const BTRFS_SUBVOLUME_ROOT_INODE: u64 = 256;

/// What:
/// `subvolume_root_of` goes up from a folder to the top of the btrfs subvolume it lies in.
/// Why:
/// btrfs refuses the question for the flags everywhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let at = realpathSync(folder); ; at = dirname(at)) if (statSync(at).ino === 256) return at;
/// ```
fn subvolume_root_of(folder: &Path) -> Option<std::path::PathBuf> {
    // What:     `canonicalize` resolves symbolic links and relative parts; `.ok()?` gives up on an error.
    // Why:      going up from a link would leave the drive the folder is really on.
    //
    // In TS you'd write (pseudocode):
    // const resolved = realpathSync(folder);
    let resolved: std::path::PathBuf = std::fs::canonicalize(folder).ok()?;
    for ancestor in resolved.ancestors() {
        // What:     Read the inode number of this folder; an error gives up.
        // Why:      the top folder of a subvolume has a fixed number.
        //
        // In TS you'd write (pseudocode):
        // if (statSync(ancestor).ino === BTRFS_SUBVOLUME_ROOT_INODE) return ancestor;
        let metadata: std::fs::Metadata = std::fs::metadata(ancestor).ok()?;
        if metadata.ino() == BTRFS_SUBVOLUME_ROOT_INODE {
            return Some(ancestor.to_path_buf());
        }
    }
    return None;
}

/// What:
/// `read_btrfs_subvolume_read_only` reads the btrfs subvolume read-only flag with an ioctl.
/// Why:
/// a read-only snapshot showed no other read-only flag in the Linux measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBtrfsSubvolumeReadOnly(folder: string, fileSystem: string | undefined): boolean | undefined { ... }
/// ```
pub(super) fn read_btrfs_subvolume_read_only(
    folder: &Path,
    file_system: Option<&str>,
) -> Option<bool> {
    // What:     Only a btrfs folder has a btrfs subvolume flag; every other file system gives `None`.
    // Why:      calling the btrfs ioctl on another file system only wastes a syscall.
    //
    // In TS you'd write (pseudocode):
    // if (fileSystem !== "btrfs") return undefined;
    if file_system != Some("btrfs") {
        return None;
    }
    // What:     Find the top folder of the subvolume; `?` answers `None` without one.
    // Why:      btrfs tells the flags only there.
    //
    // In TS you'd write (pseudocode):
    // const top = subvolumeRootOf(folder); if (top === undefined) return undefined;
    let top: std::path::PathBuf = subvolume_root_of(folder)?;
    // What:     Open that folder read-only to get a descriptor for the ioctl.
    // Why:      the ioctl takes a file descriptor, not a path.
    //
    // In TS you'd write (pseudocode):
    // let file;
    // try { file = fs.openSync(top, "r"); } catch { return undefined; }
    let file = match std::fs::File::open(&top) {
        Ok(handle) => handle,
        Err(_) => return None,
    };
    // What:     `0_u64` is the flags output buffer the ioctl fills; `mut` lets the syscall write it.
    // Why:      the ioctl writes the subvolume's flags into this 64-bit integer.
    //
    // In TS you'd write (pseudocode):
    // const flags = Buffer.alloc(8);
    let mut flags: u64 = 0;
    // What:     Call `ioctl` through the `unsafe` block with the descriptor, request number and flag pointer.
    // Why:      Rust's standard library exposes no btrfs subvolume flag call.
    // Gotcha:   `unsafe` means the compiler cannot check the pointer; `&mut flags` points to a live 64-bit integer the kernel writes.
    //
    // In TS you'd write (pseudocode):
    // const result = ioctl(fd, BTRFS_IOC_SUBVOL_GETFLAGS, flags);
    let result: i32 = unsafe {
        libc::ioctl(
            file.as_raw_fd(),
            BTRFS_IOC_SUBVOL_GETFLAGS,
            &mut flags as *mut u64,
        )
    };
    // What:     A nonzero ioctl result means the flag could not be read.
    // Why:      an error answer must leave the flag unknown, not guess a snapshot.
    //
    // In TS you'd write (pseudocode):
    // if (result !== 0) return undefined;
    if result != 0 {
        return None;
    }
    // What:     Test the read-only bit in the returned flags word.
    // Why:      bit 2 (`1 << 1`) is btrfs's read-only subvolume flag.
    //
    // In TS you'd write (pseudocode):
    // return (flags & BTRFS_SUBVOL_RDONLY) !== 0;
    return Some((flags & BTRFS_SUBVOL_RDONLY) != 0);
}
