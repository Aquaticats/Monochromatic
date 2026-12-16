//! What:
//! The deepest entry at or above a path that is there,
//! and the deepest folder at or above a path that is there.
//! Why:
//! Every question the mount rule asks starts from the folder that held a missing path,
//! and an entry that is a link whose target is not there is a state of its own rather than the kernel's answer that a
//! folder was deleted.
//! It sits in a file of its own because `src/lean_mounts/absence.rs` has no code line left for it (`rust/max-lines`,
//! 300),
//! which is the same reason that rule sits in a file of its own beside `src/lean_mounts.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function nearestExistingEntry(path: string): string | undefined
//! export function nearestExistingDirectory(path: string): string | undefined
//! ```

/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and the owned path types:
/// the path asked about,
/// and the folder answered.
/// Why:
/// The question is about a path and the answer is a folder,
/// so the borrowed spelling comes in and an owned copy goes out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// type PathBuf = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `pub(super) fn nearest_existing_entry(path: &Path) -> Option<PathBuf>` is the deepest entry at or above a path that is there,
/// whether it is a folder or not.
/// Why:
/// `nearest_existing_directory` answers `None` for a path under a link that leads nowhere,
/// and that answer stood for `Gone` with no reading of the mount table,
/// the register or the record asked at all:
/// a mount point whose folder went with its dataset leaves exactly such a link,
/// so the absence below it is no more the pass's to rest on than one under an empty folder.
/// `Option<PathBuf>` says "no entry at all" without a separate flag
/// (`PathBuf` alone could not,
/// and `&Path` would lend a path the caller may already have dropped).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nearestExistingEntry = (path: string): string | undefined => { for (const above of ancestors(path)) { if (lstatSync(above, { throwIfNoEntry: false }) !== undefined) return above; } return undefined; };
/// ```
pub(super) fn nearest_existing_entry(path: &Path) -> Option<PathBuf> {
    for above in path.ancestors() {
        // What: `std::fs::symlink_metadata(above)` is the entry at this spelling itself, without following a link at its name.
        // Why: an entry that is a link whose target is gone is still an entry, and the caller has to be told it is there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lstatSync(above, { throwIfNoEntry: false }) !== undefined) return above;
        // ```
        if std::fs::symlink_metadata(above).is_ok() {
            return Some(above.to_path_buf());
        }
    }
    return None;
}

/// What:
/// `pub(super) fn nearest_existing_directory(path: &Path) -> Option<PathBuf>` is the deepest folder at or above a path that is there.
/// Why:
/// It is the folder a file system that is not mounted would be mounted at,
/// and `None` means the whole path to the root is there,
/// which no absence below a missing folder can be said of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nearestExistingDirectory = (path: string): string | undefined => { for (const above of ancestors(path)) { const link = lstatSync(above, { throwIfNoEntry: false }); if (link === undefined) continue; const found = statSync(above, { throwIfNoEntry: false }); return found !== undefined && found.isDirectory() ? above : undefined; } return undefined; };
/// ```
pub(super) fn nearest_existing_directory(path: &Path) -> Option<PathBuf> {
    for above in path.ancestors() {
        let Ok(found) = std::fs::symlink_metadata(above) else {
            continue;
        };
        // What: `std::fs::metadata(above)` is this entry's target when it is a symbolic link, and the entry itself otherwise.
        // Why: a folder reached through a link is the folder the mount table names its mount point as, and reading the link as
        // "not a folder" answered `Gone` about every path under it on no reading at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = found.isSymbolicLink() ? statSync(above, { throwIfNoEntry: false }) : found;
        // ```
        let target = if found.is_symlink() {
            match std::fs::metadata(above) {
                Ok(reached) => reached,
                Err(_) => return None,
            }
        } else {
            found
        };
        return if target.is_dir() {
            Some(above.to_path_buf())
        } else {
            None
        };
    }
    return None;
}
