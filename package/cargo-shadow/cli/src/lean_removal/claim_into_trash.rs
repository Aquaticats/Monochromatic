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
/// Imports the file numbers and handle fingerprint a claim compares and the call that reads them.
use super::claim_identity::{
    ClaimIdentity,
    claim_identity_of,
};
/// Imports the item as it was judged.
use super::item_and_deletion_record::Item;
/// Imports the refusals the claim answers with.
use super::refusal_text::Refusal;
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
/// export const itemOf = (path: string): Item => ({ path, identity: claimIdentityOf(path) });
/// ```
pub fn item_of(path: &Path) -> io::Result<Item> {
    return Ok(Item {
        path: path.to_path_buf(),
        identity: claim_identity_of(path)?,
    });
}

/// A non-hexadecimal prefix keeps an older sweep from parsing this name as an inode-only claim.
const CLAIM_VERSION: &str = "h1";

/// What:
/// Form the prefix carrying the entire judgement and the claim's process,
/// time and serial.
/// Why:
/// The rename itself persists the identity.
/// If the filesystem cannot fit the original name after this prefix,
/// a shorter display label preserves all the evidence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const trashPrefix = (item: Item, serial: number) => [version, pid, now(), serial, ...fields(item.identity)].join('-');
/// ```
fn trash_prefix(
    item: &Item,
    serial: u64,
) -> String {
    let nanos: u128 = match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_nanos(),
        Err(_) => 0,
    };
    return format!(
        "{CLAIM_VERSION}-{}-{nanos}-{serial}-{:x}-{:x}-{}",
        std::process::id(),
        item.identity.device,
        item.identity.inode,
        item.identity.fingerprint_field(),
    );
}

/// What:
/// Recover the judged identity only from a complete claim in the current format.
/// Why:
/// A legacy device and inode can match a replacement.
/// A sweep must have the recorded handle fingerprint before it can compare an entry,
/// even if its name contains hyphens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const judgedIdentityOfTrashName = (path: string) => parseCurrentClaim(basename(path))?.identity;
/// ```
pub fn judged_identity_of_trash_name(path: &Path) -> Option<ClaimIdentity> {
    let name = name_of(path);
    let (version, rest) = name.split_once('-')?;
    if version != CLAIM_VERSION {
        return None;
    }
    let (pid, after_process) = rest.split_once('-')?;
    let (nanos, after_time) = after_process.split_once('-')?;
    let (serial, evidence) = after_time.split_once('-')?;
    for number in [pid, nanos, serial] {
        if number.is_empty() || !number.bytes().all(|byte| return byte.is_ascii_digit()) {
            return None;
        }
    }
    let (device, after_device) = evidence.split_once('-')?;
    let (inode, after_inode) = after_device.split_once('-')?;
    let (digest, base) = after_inode.split_once('-')?;
    if base.is_empty() || !all_hex(device) || !all_hex(inode) || !all_hex(digest) {
        return None;
    }
    return ClaimIdentity::recorded(
        u64::from_str_radix(device, 16).ok()?,
        u64::from_str_radix(inode, 16).ok()?,
        digest,
    );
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
/// What:
/// `pub fn claim_order_of_trash_name(path: &Path) -> (u128, u64)` is when a claim was made,
/// as the nanoseconds and the serial number its name records.
/// `u128` and `u64` (not `u32` or `i64`) are the unsigned whole numbers those two were written from.
/// A name that records neither answers zeros.
/// Why:
/// Claims an earlier run left are removed in the order they were made,
/// and a name sorts by its process id first,
/// which says nothing of age.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimOrderOfTrashName = (path: string): [bigint, number] => { const [, , nanos, serial] = basename(path).split('-'); return [BigInt(nanos ?? 0), Number(serial ?? 0)]; }
/// ```
pub fn claim_order_of_trash_name(path: &Path) -> (u128, u64) {
    let name = name_of(path);
    // What: `name.split('-').skip(2)` walks the parts of the name after the version and the process id.
    // Why: the next two are the time and the serial number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = name.split('-').slice(2)
    // ```
    let mut parts = name.split('-').skip(2);
    // What: `.next().and_then(...).unwrap_or(0)` reads the next part as a number,
    // and answers zero when there is none or it is not one.
    // Why: an odd name must still have a place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nanos = Number(parts.shift()) || 0
    // ```
    let nanos: u128 = parts
        .next()
        .and_then(|part| return part.parse().ok())
        .unwrap_or(0);
    let serial: u64 = parts
        .next()
        .and_then(|part| return part.parse().ok())
        .unwrap_or(0);
    return (nanos, serial);
}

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
    let before: ClaimIdentity = match claim_identity_of(&item.path) {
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
    let prefix = trash_prefix(item, serial);
    let original = name_of(&item.path);
    let mut label = original.as_str();
    let target = loop {
        let candidate = trash.join(format!("{prefix}-{label}"));
        let left = crate::lean_mounts::the_mount_point_whose_file_system_left(mount_points);
        if let Some(folder) = left {
            return Err(Refusal::AFileSystemLeft {
                path: item.path.clone(),
                folder,
            });
        }
        match renameat_with(CWD, &item.path, CWD, &candidate, RenameFlags::NOREPLACE) {
            Ok(()) => break candidate,
            Err(rustix::io::Errno::NAMETOOLONG) if label == original && label != "entry" => {
                label = "entry";
            }
            Err(rustix::io::Errno::NOENT) => return Err(Refusal::Gone(item.path.clone())),
            Err(code) => {
                return Err(Refusal::Io {
                    path: item.path.clone(),
                    error: io::Error::from(code),
                });
            }
        }
    };
    let after: ClaimIdentity = match claim_identity_of(&target) {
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
