//! What:
//! Whether a missing folder's record entry counts as deleted.
//! Why:
//! A folder missing from the record is judged by its parent's recorded device and inode,
//! and an entry with no evidence at all is one an earlier take-over wrote for a missing folder,
//! so it can never match a parent and must go by itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-entry-provably-deleted.ts
//! export function provablyDeleted(entry: InstalledFolderEntry): boolean
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports the metadata trait that answers a folder's device number and inode.
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;

/// Imports the entry type whose folder is judged.
use super::InstalledFolderEntry;

/// What:
/// Whether an entry's missing folder counts as deleted.
/// Why:
/// A parent on the recorded file system that can be listed is the evidence the folder was deleted,
/// and an entry with zero parent evidence and no tools is taken as deleted too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function provablyDeleted(entry: InstalledFolderEntry): boolean {
///   if (entry.parentDevice === 0 && entry.parentInode === 0 && isEmpty(entry.tools)) return true
///   const parent = entry.folder.parent(); if (!parent) return false
///   let metadata; try { metadata = statSync(parent) } catch { return false }
///   if (!metadata.isDirectory()) return false
///   try { readdirSync(parent) } catch { return false }
///   return metadata.dev === entry.parentDevice && metadata.ino === entry.parentInode
/// }
/// ```
pub(super) fn provably_deleted(entry: &InstalledFolderEntry) -> bool {
    // What: whether the entry carries no evidence of its folder at all.
    // Why: an earlier take-over wrote such an entry for a missing folder, and no parent can match zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (entry.parentDevice === 0 && entry.parentInode === 0 && isEmpty(entry.tools)) return true
    // ```
    if entry.parent_device == 0 && entry.parent_inode == 0 && entry.tools.is_empty() {
        return true;
    }
    // What: the folder above the missing one, when the path has one.
    // Why: the recorded device and inode of that parent are the evidence of a deletion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = entry.folder.parent(); if (!parent) return false
    // ```
    let Some(parent) = entry.folder.parent() else {
        return false;
    };
    // What: the parent folder's metadata.
    // Why: a missing parent is what a disk that is not mounted looks like, so it is not deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metadata; try { metadata = statSync(parent) } catch { return false }
    // ```
    let metadata: fs::Metadata = match fs::metadata(parent) {
        Ok(found) => found,
        Err(_) => return false,
    };
    // What: whether the parent is a listable folder.
    // Why: an unlistable or non-folder parent gives no evidence that the folder was deleted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!metadata.isDirectory() || readdirFails(parent)) return false
    // ```
    if !metadata.is_dir() || fs::read_dir(parent).is_err() {
        return false;
    }
    #[cfg(unix)]
    {
        // What: whether the parent still has the device and inode the entry recorded.
        // Why: another file system or a replaced parent is a disk that is not mounted, not a deletion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return metadata.dev === entry.parentDevice && metadata.ino === entry.parentInode
        // ```
        return metadata.dev() == entry.parent_device && metadata.ino() == entry.parent_inode;
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        return false;
    }
}
