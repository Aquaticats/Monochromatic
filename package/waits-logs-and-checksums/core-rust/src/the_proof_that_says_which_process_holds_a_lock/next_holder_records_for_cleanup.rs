//! What:
//!  One bounded listing of holder records in the folder a pass has already opened.
//! Why:
//!  On the checkout of issue 6923 the first reading held only records from another machine.
//!  None could be removed,
//!  so reopening at the beginning never reached the local records behind them.
//!  A directory position can guide cleanup.
//!  It cannot select evidence for clearing a lock.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const records = readGroup(openFolder, limit, forCleanup);
//! ```

/// The directory listing and the stat call that reads one entry without following a link.
use rustix::fs::{
    AtFlags,
    Dir,
    DirEntry,
    FileType,
    statat,
};
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
/// The extended attribute calls that save and clear a cleanup position on the open folder.
use rustix::fs::{
    XattrFlags,
    fgetxattr,
    fremovexattr,
    fsetxattr,
};
/// The owned name that carries an entry's bytes as the kernel gave them.
use std::ffi::OsString;
/// The open folder descriptor that every listing and attribute call uses.
use std::fs::File;
/// The Unix extension that builds an entry name from raw bytes.
use std::os::unix::ffi::OsStringExt;

/// A hint on the open record directory itself,
/// so replacing the directory starts a fresh scan.
/// The value is the kernel's opaque position as a little-endian signed integer.
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
const NEXT_ENTRY: &str = "user.monochromatic.lock-holder-offset";

/// What:
///  Start the listing where another cleanup stopped if the file system accepts that position.
/// Why:
///  A stale or damaged hint must not fail a Git command.
///  Directory positions are opaque,
///  so no arithmetic estimates a name from a position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const resumed = position > 0 && seek(folder, position);
/// ```
#[cfg(all(target_os = "linux", target_pointer_width = "64"))]
fn resume(
    folder: &File,
    entries: &mut Dir,
) -> bool {
    let mut bytes: [u8; size_of::<i64>()] = [0; size_of::<i64>()];
    let Ok(length) = fgetxattr(folder, NEXT_ENTRY, bytes.as_mut_slice()) else {
        return false;
    };
    let position: i64 = i64::from_le_bytes(bytes);
    return length == bytes.len() && position > 0 && entries.seek(position).is_ok();
}

/// What:
///  Whether this entry names a regular file,
///  including when the listing omitted the type.
/// Why:
///  A directory can hold unrelated entries.
///  The reader still refuses links and opens without waiting on a pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return (entry.type ?? lstatAt(folder, entry.name).type) === 'file';
/// ```
fn is_regular(
    folder: &File,
    entry: &DirEntry,
) -> bool {
    match entry.file_type() {
        FileType::RegularFile => return true,
        FileType::Unknown => {
            let metadata = match statat(folder, entry.file_name(), AtFlags::SYMLINK_NOFOLLOW) {
                Ok(metadata) => metadata,
                Err(_) => return false,
            };
            return FileType::from_raw_mode(metadata.st_mode) == FileType::RegularFile;
        }
        _other => return false,
    }
}

/// Which use of a listing permits a nonzero starting position.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Reading {
    /// All records used to judge a lock come from the first bounded group.
    LockProof,
    /// With no lock to judge a pass may start at the saved position.
    Cleanup,
}

/// What:
///  Regular names and their inode numbers in a bounded listing of the open record directory.
/// Why:
///  The directory handle keeps the reading and removal together if the folder moves.
///  An inode check can also recognize a name already reused inside that folder.
///  Only a cleanup reading may move the position.
///  Competing passes can repeat work.
///  A crash can leave a group until the next traversal.
///  Unsupported attributes leave the first reading available.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = listFrom(openFolder, forCleanup ? savedPosition : start, limit);
/// if (forCleanup) savePosition(entries.length === limit ? entries.at(-1).next : undefined);
/// ```
pub(super) fn listed_records(
    folder: &File,
    limit: usize,
    purpose: Reading,
) -> Option<Vec<(OsString, u64)>> {
    let mut entries: Dir = Dir::read_from(folder).ok()?;
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    let resumed: bool = purpose == Reading::Cleanup && resume(folder, &mut entries);
    #[cfg(not(all(target_os = "linux", target_pointer_width = "64")))]
    let _always_the_first_group = purpose;
    let group: Group = next_group(folder, &mut entries, limit);
    #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
    {
        // A resumed reading that met the end forgets its position, so another pass starts over.
        if resumed && group.ended {
            let _cleared = fremovexattr(folder, NEXT_ENTRY);
        }
        if let (Reading::Cleanup, Some(position)) = (purpose, group.next)
            && !group.ended
        {
            let _saved = fsetxattr(
                folder,
                NEXT_ENTRY,
                &position.to_le_bytes(),
                XattrFlags::empty(),
            );
        }
    }
    return Some(group.names);
}

/// What:
///  One group of entries of a listing:
///  the regular names with their file numbers,
///  where the listing stands after them,
///  and whether it met its end.
///  `Option<i64>` is `number | undefined`.
/// Why:
///  A cleanup saves the position and a sweep of the whole folder stops at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Group = { names: [string, bigint][]; next?: bigint; ended: boolean };
/// ```
pub struct Group {
    /// The regular files of the group.
    pub names: Vec<(OsString, u64)>,
    /// The kernel's position after the last entry of a full group.
    pub next: Option<i64>,
    /// Whether the folder has no entry after these.
    pub ended: bool,
}

/// What:
///  The next `limit` entries of an open listing.
///  `&mut Dir` lends the listing and lets this function advance it.
/// Why:
///  A command's pass reads one group,
///  and a sweep of the whole folder reads group after group from one listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const group = nextGroup(folder, entries, limit);
/// ```
pub fn next_group(
    folder: &File,
    entries: &mut Dir,
    limit: usize,
) -> Group {
    let mut group: Group = Group {
        names: Vec::new(),
        next: None,
        ended: false,
    };
    let mut remaining: usize = limit;
    while remaining != 0 {
        let Some(Ok(entry)) = entries.read() else {
            group.ended = true;
            break;
        };
        let bytes: &[u8] = entry.file_name().to_bytes();
        if bytes == b"." || bytes == b".." {
            continue;
        }
        remaining -= 1;
        if is_regular(folder, &entry) {
            group
                .names
                .push((OsString::from_vec(bytes.to_vec()), entry.ino()));
        }
        #[cfg(all(target_os = "linux", target_pointer_width = "64"))]
        if remaining == 0 {
            group.next = Some(entry.offset());
        }
    }
    return group;
}

/// What:
///  The cleanup listing in directory order for its controls.
/// Why:
///  The controls advance a position on one open and check it from another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = readGroup(open(path), limit, cleanup).map(entry => entry.name);
/// ```
#[cfg(all(
    any(test, feature = "test-only-switches"),
    target_os = "linux",
    target_pointer_width = "64"
))]
pub fn next_names(
    path: &std::path::Path,
    limit: usize,
) -> Option<Vec<OsString>> {
    /// Opens the record directory as the folder a listing reads.
    use crate::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
    let folder = open_folder(path).ok()?;
    let names = listed_records(&folder, limit, Reading::Cleanup)?;
    return Some(
        names
            .into_iter()
            .map(|(name, _inode)| return name)
            .collect(),
    );
}

/// The positions from interrupted or concurrent cleanup and the names the listing must skip.
#[cfg(all(test, target_os = "linux", target_pointer_width = "64"))]
#[path = "next_holder_records_for_cleanup_tests.rs"]
mod tests;
