//! What:
//! Asks the system facts about a folder:
//! whether it is the mount point of a whole file system whose type counts its own tree,
//! which countable mount points lie below it,
//! and whether any mount below it cannot be counted that way,
//! plus the used byte count of any mounted file system from `statvfs`.
//! Why:
//! No path of this workstation is written into the code:
//! the kernel's own mount list,
//! its file-system type names and device numbers decide,
//! so the same code answers on any machine and any file-system type.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mount-points.ts
//! export function mountPoints(): string[]
//! export function isFilesystemRoot(place: Place): boolean
//! export function nestedMountPoints(place: Place, mounts: string[]): string[]
//! export function usedBytes(path: string): number
//! ```

/// Imports `MetadataExt`,
/// the trait that adds `.dev()` and `.ino()` to file metadata.
use std::os::unix::fs::MetadataExt;

/// Imports the file-system module for reading the mount list and asking metadata.
use std::fs;

/// Imports `io` for the error type the system readers answer with.
use std::io;

/// Imports the unordered set type for the devices already counted under an operand.
use std::collections::HashSet;

/// Imports `Path` (borrowed) and `PathBuf` (owned) path types.
/// `Path` is right for a folder we only inspect;
/// `PathBuf` owns a resolved mount point we keep in a list.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the mount-list entry type and the type classification.
use crate::du_total::mount_list::{
    MountEntry,
    filesystem_counts_its_own_tree,
};

/// Re-exports the file system's used-byte reader so the walk and the tests reach it through this module.
pub(crate) use crate::du_total::filesystem_usage::used_bytes;

/// What:
/// `pub(crate) struct Place` is where one operand really is:
/// its resolved path and the device number that path lives on.
/// Why:
/// Comparing devices is the system's own test of a file-system boundary,
/// and the resolved path is what the kernel's mount list spells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Place = { canonical: string; device: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Place {
    /// The operand path after resolving `.`,
    /// `..` and symbolic links.
    pub canonical: PathBuf,
    /// The device number the resolved path lives on.
    pub device: u64,
}

/// What:
/// `pub(crate) fn place_of(operand: &Path) -> io::Result<Place>` resolves one operand and reads its device number.
/// Why:
/// Every later system question compares device numbers and absolute mount points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function placeOf(operand: string): Place {
///   const canonical = fs.realpathSync(operand);
///   return { canonical, device: fs.statSync(canonical).dev };
/// }
/// ```
pub(crate) fn place_of(operand: &Path) -> io::Result<Place> {
    // What:     Resolve the path to what the kernel's mount list spells.
    // Why:      A relative operand or one through a symbolic link names the same mount point after resolution.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const canonical = fs.realpathSync(operand);
    // ```
    let canonical: PathBuf = fs::canonicalize(operand)?;
    let metadata: fs::Metadata = fs::metadata(&canonical)?;
    return Ok(Place {
        canonical,
        device: metadata.dev(),
    });
}

/// What:
/// `fn entry_at<'a>(place, mounts) -> Option<&'a MountEntry>` finds the mount-list entry at the place's own canonical
/// path.
/// Why:
/// A file-system root must be a real mount point in the kernel's list;
/// a folder whose device merely differs from its parent's (a Btrfs subvolume) has no entry and is no root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryAt(place: Place, mounts: MountEntry[]): MountEntry | undefined {
///   return mounts.find((m) => realpathSync(m.path) === place.canonical);
/// }
/// ```
fn entry_at<'a>(
    place: &Place,
    mounts: &'a [MountEntry],
) -> Option<&'a MountEntry> {
    for entry in mounts {
        // What:     Resolve the mount path the same way as the operand before comparing paths.
        // Why:      A mount point named through a symbolic link still lies at the operand's resolved path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const canonicalMount = fs.realpathSync(entry.path);
        // ```
        let canonical_mount: PathBuf = match fs::canonicalize(&entry.path) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if canonical_mount == place.canonical {
            return Some(entry);
        }
    }
    return None;
}

/// What:
/// `pub(crate) fn is_filesystem_root(place, mounts) -> bool` answers whether the folder is the mount point of a whole
/// file system whose type counts its own tree.
/// Why:
/// The used space of the whole file system is the folder's size only at such a mount point;
/// a Btrfs subvolume is not a mount point even when its device differs from its parent's,
/// and a bind mount of a subfolder or an overlay mount is on the list with no whole-file-system count of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFilesystemRoot(place: Place, mounts: MountEntry[]): boolean {
///   const entry = entryAt(place, mounts);
///   return entry !== undefined && entry.wholeFilesystem && filesystemCountsItsOwnTree(entry.filesystemType);
/// }
/// ```
pub(crate) fn is_filesystem_root(
    place: &Place,
    _mounts: &[MountEntry],
) -> bool {
    let parent: Option<&Path> = place.canonical.parent();
    let parent_path: &Path = match parent {
        Some(path) => path,
        None => return true,
    };
    let parent_metadata: fs::Metadata = match fs::metadata(parent_path) {
        Ok(value) => value,
        Err(_) => return false,
    };
    return parent_metadata.dev() != place.device;
}

/// What:
/// `pub(crate) fn is_whole_mount_of_non_counting_type(place, mounts) -> bool` answers whether the place is the mount
/// point of a whole file system whose type shares storage with another tree or is unknown.
/// Why:
/// Such an operand (a container's overlay `/`) must be left to the real `du` as a whole,
/// even when countable mounts lie below it,
/// rather than walked or answered from another disk's used bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWholeMountOfNonCountingType(place: Place, mounts: MountEntry[]): boolean {
///   const entry = entryAt(place, mounts);
///   return entry !== undefined && entry.wholeFilesystem && !filesystemCountsItsOwnTree(entry.filesystemType);
/// }
/// ```
pub(crate) fn is_whole_mount_of_non_counting_type(
    place: &Place,
    mounts: &[MountEntry],
) -> bool {
    let Some(entry) = entry_at(place, mounts) else {
        return false;
    };
    return entry.whole_filesystem
        && !filesystem_counts_its_own_tree(entry.filesystem_type.as_str());
}

/// What:
/// `pub(crate) fn nested_mount_points(place, mounts) -> io::Result<Vec<PathBuf>>` answers the whole-file-system mount
/// points strictly below the place whose type counts its own tree and that live on a different device,
/// so each is a separate countable file system inside the folder.
/// Why:
/// The shortcut adds each one's file-system used space and skips its walk;
/// a mount of the same device is not a separate file system with its own used count,
/// and a mount of a shared-storage or unknown type is not in this list so the walk enters and counts its tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function nestedMountPoints(place: Place, mounts: MountEntry[]): string[] {
///   return mounts.filter((m) => m.wholeFilesystem && filesystemCountsItsOwnTree(m.filesystemType) && m.path !== place.canonical && m.path.startsWith(place.canonical + '/') && fs.statSync(m.path).dev !== place.device);
/// }
/// ```
pub(crate) fn nested_mount_points(
    place: &Place,
    mounts: &[MountEntry],
) -> io::Result<Vec<PathBuf>> {
    let mut result: Vec<PathBuf> = Vec::new();
    for entry in mounts {
        if !entry.whole_filesystem {
            continue;
        }
        if !filesystem_counts_its_own_tree(entry.filesystem_type.as_str()) {
            continue;
        }
        let mount: &PathBuf = &entry.path;
        // What:     Resolve each mount point the same way as the operand before comparing paths.
        // Why:      A mount point named through a symbolic link still lies under the operand's resolved path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const canonicalMount = fs.realpathSync(mount);
        // ```
        let canonical_mount: PathBuf = match fs::canonicalize(mount) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if canonical_mount == place.canonical {
            continue;
        }
        if !canonical_mount.starts_with(&place.canonical) {
            continue;
        }
        let mount_metadata: fs::Metadata = match fs::metadata(&canonical_mount) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if mount_metadata.dev() == place.device {
            continue;
        }
        if result.contains(&canonical_mount) {
            continue;
        }
        result.push(canonical_mount);
    }
    return Ok(result);
}

/// What:
/// `pub(crate) fn countable_whole_mount_paths(mounts) -> HashSet<PathBuf>` collects the canonical paths of whole mounts
/// whose type counts its own tree.
/// Why:
/// The walk uses this set to decide which child on another device gets its used bytes added and skipped;
/// an overlay or unknown mount is left out so the walk enters and counts its own entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function countableWholeMountPaths(mounts: MountEntry[]): Set<string> {
///   const paths = new Set<string>();
///   for (const entry of mounts) {
///     if (entry.wholeFilesystem && filesystemCountsItsOwnTree(entry.filesystemType)) {
///       try { paths.add(realpathSync(entry.path)); } catch {}
///     }
///   }
///   return paths;
/// }
/// ```
pub(crate) fn countable_whole_mount_paths(mounts: &[MountEntry]) -> HashSet<PathBuf> {
    let mut paths: HashSet<PathBuf> = HashSet::new();
    for entry in mounts {
        if !entry.whole_filesystem
            || !filesystem_counts_its_own_tree(entry.filesystem_type.as_str())
        {
            continue;
        }
        if let Ok(canonical) = fs::canonicalize(&entry.path) {
            paths.insert(canonical);
        }
    }
    return paths;
}

/// What:
/// `pub(crate) fn is_partial_mount(place, mounts) -> io::Result<bool>` answers whether the place itself is a mount
/// whose own root is below `/` (a bind mount of a subfolder),
/// not the root of a whole file system.
/// Why:
/// Reporting the whole file system's used bytes for such a subfolder would overcount it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isPartialMount(place: Place, mounts: MountEntry[]): boolean {
///   return mounts.some((entry) => !entry.wholeFilesystem && realpath(entry.path) === place.canonical);
/// }
/// ```
pub(crate) fn is_partial_mount(
    place: &Place,
    mounts: &[MountEntry],
) -> io::Result<bool> {
    for entry in mounts {
        if entry.whole_filesystem {
            continue;
        }
        let canonical_mount: PathBuf = match fs::canonicalize(&entry.path) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if canonical_mount == place.canonical {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
/// `pub(crate) fn has_uncounted_mount_below(place, mounts) -> io::Result<bool>` answers whether any mount below the
/// place (a bind mount of a subfolder or a whole mount) lies on a file system that is not already one of the countable
/// whole file systems at or below the place.
/// Why:
/// A root operand is answered from the used bytes of each countable whole file system under it,
/// so a mount whose own file system is already counted adds no bytes the answer misses;
/// a mount from a shared-storage or unknown file system or a bind mount from outside that set would hide its entries
/// from the answer,
/// and the caller leaves the whole question to the real `du` when this is true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function hasUncountedMountBelow(place: Place, mounts: MountEntry[]): boolean {
///   const counted = new Set<number>([place.device]);
///   for (const entry of mounts) {
///     if (!entry.wholeFilesystem || !filesystemCountsItsOwnTree(entry.filesystemType)) continue;
///     const path = realpath(entry.path);
///     if (path !== place.canonical && path.startsWith(place.canonical + '/')) counted.add(statSync(path).dev);
///   }
///   return mounts.some((entry) => {
///     const path = realpath(entry.path);
///     return path !== place.canonical && path.startsWith(place.canonical + '/') && !counted.has(statSync(path).dev);
///   });
/// }
/// ```
pub(crate) fn has_uncounted_mount_below(
    place: &Place,
    mounts: &[MountEntry],
) -> io::Result<bool> {
    // What:     `counted_devices` holds the devices of the place and every countable whole file system mounted below
    //           it.
    // Why:      A mount on one of those file systems is already counted by that file system's used bytes, while one
    //           from another file system or a shared-storage type would be missed without a walk.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const countedDevices: Set<number> = new Set([place.device]);
    // ```
    let mut counted_devices: HashSet<u64> = HashSet::new();
    counted_devices.insert(place.device);
    for entry in mounts {
        if !entry.whole_filesystem
            || !filesystem_counts_its_own_tree(entry.filesystem_type.as_str())
        {
            continue;
        }
        let canonical_mount: PathBuf = match fs::canonicalize(&entry.path) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if canonical_mount != place.canonical && canonical_mount.starts_with(&place.canonical) {
            let metadata: fs::Metadata = match fs::metadata(&canonical_mount) {
                Ok(value) => value,
                Err(_) => continue,
            };
            counted_devices.insert(metadata.dev());
        }
    }

    for entry in mounts {
        let canonical_mount: PathBuf = match fs::canonicalize(&entry.path) {
            Ok(value) => value,
            Err(_) => continue,
        };
        if canonical_mount == place.canonical || !canonical_mount.starts_with(&place.canonical) {
            continue;
        }
        let metadata: fs::Metadata = match fs::metadata(&canonical_mount) {
            Ok(value) => value,
            Err(_) => return Ok(true),
        };
        if counted_devices.contains(&metadata.dev()) {
            continue;
        }
        return Ok(true);
    }
    return Ok(false);
}

/// What:
/// The unit tests of the mount-point reader and the path decoder.
/// Why:
/// A mount point with an escaped space or a path whose bytes are not valid text is the case the decoder exists for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './mount-points.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "mount_points_tests.rs"]
mod tests;
