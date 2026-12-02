//! What:
//! The claim of one item for removal:
//! read its identity,
//! move it into the trash by a rename that never replaces,
//! and read the identity again.
//! Why:
//! The rename is what makes one owner per item:
//! a second tool that races finds the item gone,
//! and a path swapped between the check and the rename is left in the trash,
//! where the next real pass's sweep deletes it and prints a line naming what it deleted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function itemOf(path: string): Item
//! function trashName(trash: string, item: string, serial: number): string
//! export function claimIntoTrash(item: Item, trash: string, serial: number): string  // throws Refusal
//! ```
/// Imports the item as it was judged.
use super::item_and_deletion_record::Item;
/// Imports the refusals the claim answers with.
use super::refusal_text::Refusal;
/// Imports the device and inode the claim compares and the call that reads them.
use crate::lean_identity::{
    Identity,
    identity_of,
};
/// Imports the final component of a path as text.
use crate::lean_text::name_of;
/// Imports the rename that fails instead of replacing.
use rustix::fs::{
    CWD,
    RenameFlags,
    renameat_with,
};
/// Imports the borrowed and owned path types the claim works with.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the directory creation the trash needs and the error kinds the claim reads.
use std::{
    fs,
    io,
};
/// What:
/// `pub fn item_of(path: &Path) -> io::Result<Item>` reads the identity an item has now.
/// Why:
/// Classification records it,
/// and the removal compares against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const itemOf = (path: string): Item => ({ path, identity: identityOf(path) });
/// ```
pub fn item_of(path: &Path) -> io::Result<Item> {
    return Ok(Item {
        path: path.to_path_buf(),
        identity: identity_of(path)?,
    });
}

/// What:
/// `fn trash_name(trash: &Path, item: &Path, serial: u64) -> PathBuf` is a name in the trash no other claim can share.
/// Why:
/// The process id,
/// the clock and a serial make each claim unique,
/// so the rename never has to replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trashName = (trash: string, item: string, serial: number) => join(trash, `${process.pid}-${Date.now()}-${serial}-${basename(item)}`);
/// ```
fn trash_name(
    trash: &Path,
    item: &Path,
    serial: u64,
) -> PathBuf {
    let nanos: u128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos(),
        Err(_) => 0,
    };
    let base: String = name_of(item);
    return trash.join(format!("{}-{nanos}-{serial}-{base}", std::process::id()));
}

/// What:
/// `pub fn claim_into_trash(item: &Item, trash: &Path, serial: u64) -> Result<PathBuf, Refusal>` moves the item into the trash
/// when it still is the judged entry,
/// for a caller whose reason rests on no mount point.
/// Why:
/// It is the claim,
/// and every removal that rests on no folder being a mount point of a file system mounted now names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const claimIntoTrash = (item: Item, trash: string, serial: number): string => claimIntoTrashUnlessAFileSystemLeft(item, trash, serial, []);
/// ```
pub fn claim_into_trash(
    item: &Item,
    trash: &Path,
    serial: u64,
) -> Result<PathBuf, Refusal> {
    return claim_into_trash_unless_a_file_system_left(item, trash, serial, &[]);
}

/// What:
/// `pub fn claim_into_trash_unless_a_file_system_left(item, trash, serial, mount_points) -> Result<PathBuf, Refusal>` moves the item into
/// the trash when it still is the judged entry
/// and a file system is mounted at every folder the reason for removing it rests on.
/// Why:
/// It is the claim for a removal that rests on an absence below a mount point,
/// and the question is asked after the identity is read and the trash is ready,
/// so it is the last act before the rename:
/// a file system unmounted inside the removal's protocol is then seen,
/// and the entry is kept rather than renamed (issue 6856).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function claimIntoTrashUnlessAFileSystemLeft(item: Item, trash: string, serial: number, mountPoints: string[]): string  // throws Refusal
/// ```
pub fn claim_into_trash_unless_a_file_system_left(
    item: &Item,
    trash: &Path,
    serial: u64,
    mount_points: &[PathBuf],
) -> Result<PathBuf, Refusal> {
    let before: Identity = match identity_of(&item.path) {
        Ok(found) => found,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return Err(Refusal::Gone(item.path.clone()));
        }
        Err(error) => {
            return Err(Refusal::Io {
                path: item.path.clone(),
                error,
            });
        }
    };
    if before != item.identity {
        return Err(Refusal::Changed {
            path: item.path.clone(),
            judged: item.identity,
            found: before,
        });
    }
    if let Err(error) = fs::create_dir_all(trash) {
        return Err(Refusal::Io {
            path: trash.to_path_buf(),
            error,
        });
    }
    let target: PathBuf = trash_name(trash, &item.path, serial);
    // What: `left` is the first of the mount points the reason for this removal rests on that the kernel says no file system is
    // mounted at now.
    // Why: the rule asked the kernel when it decided this entry was gone, and the locks, the second activity read, the process scan
    // and the identity read all stand between that question and this rename, so a file system unmounted inside them would rename the
    // entry of a workspace that is only away (issue 6856).
    // The question is asked here, after the identity was read and the trash is ready, because this is the last moment at which it can
    // be asked: the rename is the next system call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = theMountPointWhoseFileSystemLeft(mountPoints)
    // ```
    let left: Option<PathBuf> =
        crate::lean_mounts::the_mount_point_whose_file_system_left(mount_points);
    if let Some(folder) = left {
        return Err(Refusal::AFileSystemLeft {
            path: item.path.clone(),
            folder,
        });
    }
    match renameat_with(CWD, &item.path, CWD, &target, RenameFlags::NOREPLACE) {
        Ok(()) => {}
        Err(code) if code == rustix::io::Errno::NOENT => {
            return Err(Refusal::Gone(item.path.clone()));
        }
        Err(code) => {
            return Err(Refusal::Io {
                path: item.path.clone(),
                error: io::Error::from(code),
            });
        }
    }
    let after: Identity = match identity_of(&target) {
        Ok(found) => found,
        Err(error) => {
            return Err(Refusal::Io {
                path: target,
                error,
            });
        }
    };
    if after != item.identity {
        // The path was swapped between the check and the rename: what moved is not what was judged. It stays in the trash until the
        // next real pass's sweep deletes it, and that sweep prints a line naming it.
        return Err(Refusal::Changed {
            path: target,
            judged: item.identity,
            found: after,
        });
    }
    return Ok(target);
}
