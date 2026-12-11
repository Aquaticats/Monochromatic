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
//! The claim's own name is the only thing a later sweep can check its judgement against:
//! the rename that moves the entry into the trash is the write,
//! so the identity the entry was judged at travels with it in one atomic step,
//! and there is no record to create,
//! lose or clean up.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function itemOf(path: string): Item
//! function trashName(trash: string, item: Item, serial: number): string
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
/// Imports the final component of a path as text,
/// and whether a field of it is a hexadecimal number.
use crate::lean_text::{
    all_hex,
    name_of,
};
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
/// `fn trash_name(trash: &Path, item: &Item, serial: u64) -> PathBuf` is a name in the trash no other claim can share,
/// and which records what the claim judged.
/// Why:
/// A claim's own name is the only thing a later sweep can check its judgement against:
/// the rename that moves the entry into the trash is the write,
/// so the identity travels with the entry in one atomic step and there is no record to leave behind.
/// The process id,
/// the clock and a serial make each claim unique,
/// so the rename never has to replace.
/// The device and inode are hexadecimal,
/// so a long name grows by the fewest characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trashName = (trash: string, item: Item, serial: number) => join(trash, `${process.pid}-${Date.now()}-${serial}-${item.identity.device.toString(16)}-${item.identity.inode.toString(16)}-${basename(item.path)}`);
/// ```
fn trash_name(
    trash: &Path,
    item: &Item,
    serial: u64,
) -> PathBuf {
    let nanos: u128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos(),
        Err(_) => 0,
    };
    let base: String = name_of(&item.path);
    return trash.join(format!(
        "{}-{nanos}-{serial}-{:x}-{:x}-{base}",
        std::process::id(),
        item.identity.device,
        item.identity.inode
    ));
}

/// How many hyphen-separated fields a trash name carries before the entry's own name:
/// the process id,
/// the clock,
/// the claim's serial,
/// the device and the inode.
const TRASH_NAME_FIELDS: usize = 5;

/// What:
/// `pub fn judged_identity_of_trash_name(path: &Path) -> Option<Identity>` is the identity a claim's name records,
/// and nothing when the name is not one of this tool's claims.
/// Why:
/// The sweep of a trash directory deletes only what a claim moved there,
/// so it reads the judgement out of the name rather than judging the entry again:
/// an entry whose name records no device and inode was never claimed by this tool,
/// and a hand-made name that happens to look like a claim's is no judgement either.
/// A name from an older version of this tool has one field fewer and is not read as a claim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function judgedIdentityOfTrashName(path: string): Identity | undefined  // splits the basename into six fields and parses the device and inode as hexadecimal
/// ```
pub fn judged_identity_of_trash_name(path: &Path) -> Option<Identity> {
    let name: String = name_of(path);
    let mut fields = name.splitn(TRASH_NAME_FIELDS + 1, '-');
    let mut numbers: [&str; TRASH_NAME_FIELDS] = [""; TRASH_NAME_FIELDS];
    for slot in numbers.iter_mut() {
        let field: &str = fields.next()?;
        if field.is_empty() || !all_hex(field) {
            return None;
        }
        *slot = field;
    }
    let base: &str = fields.next()?;
    if base.is_empty() {
        return None;
    }
    let device: u64 = u64::from_str_radix(numbers[3], 16).ok()?;
    let inode: u64 = u64::from_str_radix(numbers[4], 16).ok()?;
    return Some(Identity {
        device,
        inode,
    });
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
    let target: PathBuf = trash_name(trash, item, serial);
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
