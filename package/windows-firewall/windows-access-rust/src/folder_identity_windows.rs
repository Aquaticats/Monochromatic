//! What:
//!     Telling one folder from another at the same path.
//! Why:
//!     An installer can rename a folder and put a new one in its place.
//!     Windows goes on reporting changes in the old one then,
//!     and whoever watches has to notice.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type FolderIdentity = { volume: bigint; file: Uint8Array };
//! export function folderIdentity(folder: string): FolderIdentity | undefined
//! ```

/// What:
///     `std::fs::{ File, OpenOptions }` open something on the disk with chosen options.
/// Why:
///     The identity is asked of an open folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open } from 'node:fs/promises';
/// ```
use std::fs::{
    File,
    OpenOptions,
};
/// What:
///     `std::os::windows::fs::OpenOptionsExt` adds the options that only Windows has.
/// Why:
///     A folder can only be opened with one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node has no such options.
/// ```
use std::os::windows::fs::OpenOptionsExt;
/// What:
///     `std::os::windows::io::AsRawHandle` lends the number by which Windows knows an open file.
/// Why:
///     The call below takes that number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `fileHandle.fd`.
/// ```
use std::os::windows::io::AsRawHandle;
/// What:
///     `std::path::Path` is a borrowed path.
/// Why:
///     The caller names the folder with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A string; paths have no type of their own.
/// ```
use std::path::Path;
/// What:
///     `windows::Win32::Foundation::HANDLE` is the type of such a number.
/// Why:
///     The `windows` crate has a type of its own for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Handle = number;
/// ```
use windows::Win32::Foundation::HANDLE;
/// What:
///     `FILE_ID_INFO` is the disk and the number of a file or folder on it,
///     `FileIdInfo` asks for that,
///     `GetFileInformationByHandleEx` is the question,
///     and `FILE_FLAG_BACKUP_SEMANTICS` allows opening a folder.
/// Why:
///     A folder keeps its number when it is renamed,
///     and a new one gets another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `stat(folder, { bigint: true })` gives `dev` and `ino`.
/// ```
use windows::Win32::Storage::FileSystem::{
    FILE_FLAG_BACKUP_SEMANTICS,
    FILE_ID_INFO,
    FileIdInfo,
    GetFileInformationByHandleEx,
};

/// What:
///     `FolderIdentity` is the disk of a folder and its number there.
/// Why:
///     Two of them are equal only for the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderIdentity = { volume: bigint; file: Uint8Array };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FolderIdentity {
    /// The number of the disk.
    volume: u64,
    /// The number of the folder on it,
    /// sixteen bytes long.
    file: [u8; 16],
}

/// What:
///     `folder_identity` asks which folder is at this path now,
///     through a link if there is one.
///     It gives `None` when no folder is there,
///     and also on disks that number nothing,
///     such as a USB stick with FAT.
/// Why:
///     Comparing it with an earlier answer shows whether another folder took the place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderIdentity(folder: string): FolderIdentity | undefined
/// ```
pub fn folder_identity(folder: &Path) -> Option<FolderIdentity> {
    let opened: File = OpenOptions::new()
        // No right at all is enough to ask, so nobody else is kept from using the folder.
        .access_mode(0)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
        .open(folder)
        .ok()?;
    let mut information: FILE_ID_INFO = FILE_ID_INFO::default();
    let size: u32 = u32::try_from(std::mem::size_of::<FILE_ID_INFO>()).ok()?;
    // SAFETY: the handle stays open during the call, and the buffer is as large as `size` says.
    unsafe {
        GetFileInformationByHandleEx(
            HANDLE(opened.as_raw_handle()),
            FileIdInfo,
            std::ptr::from_mut(&mut information).cast(),
            size,
        )
    }
    .ok()?;
    return Some(FolderIdentity {
        volume: information.VolumeSerialNumber,
        file: information.FileId.Identifier,
    });
}
