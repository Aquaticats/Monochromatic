//! What:
//! Walks the part of a folder that lies on the operand's own file system and counts each entry's allocated blocks,
//! while replacing every nested file-system root with that file system's used bytes.
//! Why:
//! This is the bounded walk that never opens the shared build folder when a folder above it is asked for its total.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // directory-walk.ts
//! export function walkOperand(place, oneFileSystem, seen): Total { ... }
//! ```

/// Imports the file-system module for reading folders and file metadata.
use std::fs;

/// Imports `HashSet`,
/// the unordered set type whose sibling `BTreeSet` keeps order (not needed here).
/// Why:
/// Devices already counted as nested file systems are remembered here.
use std::collections::HashSet;

/// Imports `io` for the error type a failed read answers with.
use std::io;

/// Imports `MetadataExt` for `.dev()`,
/// `.ino()`,
/// `.nlink()` and `.blocks()`.
use std::os::unix::fs::MetadataExt;

/// Imports `Path` (borrowed) and `PathBuf` (owned) path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the answer record,
/// shared seen record and byte-counting helpers from the parent module.
use super::{
    FilesystemSource,
    SeenObjects,
    Total,
    add_bytes,
    allocated_bytes,
};

/// Imports the place record and the system used-byte reader.
use crate::du_total::mount_points::{
    Place,
    used_bytes,
};

/// What:
/// `struct WalkState` carries the accumulated answer while one operand's own file-system entries are walked.
/// Why:
/// The recursive directory reader needs the running total,
/// the seen objects,
/// the nested file-system sources and the one-file-system decision in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkState = { oneFileSystem: boolean; countedDevices: Set<number>; seen: SeenObjects; walkedBytes: number; filesystemSources: FilesystemSource[] };
/// ```
struct WalkState<'a> {
    /// Whether `-x` asked the walk to stay on each operand's own file system.
    one_file_system: bool,
    /// Canonical mount points that are roots of whole file systems.
    whole_mounts: &'a HashSet<PathBuf>,
    /// Canonical Btrfs subvolume mount points already covered by a counted top mount's `statvfs` answer.
    covered_mounts: &'a HashSet<PathBuf>,
    /// Devices of nested file systems already added,
    /// so a second mount of the same file system is not double counted.
    counted_devices: HashSet<u64>,
    /// Files and directories already met in this invocation.
    seen: &'a mut SeenObjects,
    /// Bytes counted by walking entries on the operand's own file system.
    walked_bytes: u64,
    /// Nested file systems whose used bytes were added and skipped by the walk.
    filesystem_sources: Vec<FilesystemSource>,
}

/// What:
/// `fn walk_directory(directory, directory_device, state)` counts one directory's own entries and descends into
/// children on the same device.
/// Why:
/// This is the bounded part of the answer:
/// it never enters a child on another device,
/// so a nested file-system root's hundreds of thousands of small files are never read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walkDirectory(directory: string, directoryDevice: number, state: WalkState): void { ... }
/// ```
fn walk_directory(
    directory: &Path,
    directory_device: u64,
    state: &mut WalkState<'_>,
) -> io::Result<()> {
    // What:     Read the directory's own metadata with `symlink_metadata`, which does not follow a symbolic link.
    // Why:      `du` counts a symbolic link itself rather than the folder it points at.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const metadata = fs.lstatSync(directory);
    // ```
    let metadata: fs::Metadata = fs::symlink_metadata(directory)?;
    let identity: (u64, u64) = (metadata.dev(), metadata.ino());
    if !state.seen.directories.insert(identity) {
        return Ok(());
    }
    state.walked_bytes = add_bytes(state.walked_bytes, allocated_bytes(&metadata)?)?;

    // What:     `fs::read_dir` opens the directory and yields one entry at a time.
    // Why:      The loop needs each child's path and metadata, not the whole tree in memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of fs.readdirSync(directory, { withFileTypes: false })) { ... }
    // ```
    let entries: fs::ReadDir = fs::read_dir(directory)?;
    for entry in entries {
        let child_entry: fs::DirEntry = entry?;
        let child: PathBuf = child_entry.path();
        let child_metadata: fs::Metadata = fs::symlink_metadata(&child)?;
        if child_metadata.is_dir() {
            if child_metadata.dev() != directory_device {
                // What:     Under `-x` nothing on another device counts, whether its type is countable or foreign.
                // Why:      The real `du -x` stays on the operand's own file system and never enters a nested mount.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (state.oneFileSystem) continue;
                // ```
                if state.one_file_system {
                    continue;
                }
                // What:     A child on another device is either the root of a whole file system or a bind mount of a
                //           subfolder.
                // Why:      The whole reason the answer is fast is that this branch does not open a whole file system's
                //           root; a foreign mount's entries stay in the walk like any other folder.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const canonicalChild = realpath(child);
                // if (state.wholeMounts.has(canonicalChild)) { addUsedAndSkip(); } else { walkDirectory(child, child.dev); }
                // ```
                let canonical_child: PathBuf = fs::canonicalize(&child)?;
                // What:     A subvolume mount of an already counted Btrfs file system is skipped completely.
                // Why:      Its `statvfs` reports the whole file system again and walking it would count its tree twice.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (state.coveredMounts.has(canonicalChild)) continue;
                // ```
                if state.covered_mounts.contains(&canonical_child) {
                    continue;
                }
                if state.whole_mounts.contains(&canonical_child) {
                    if state.counted_devices.insert(child_metadata.dev()) {
                        let used: u64 = used_bytes(&child)?;
                        state.filesystem_sources.push(FilesystemSource {
                            path: child,
                            used_bytes: used,
                        });
                    }
                    continue;
                }
                walk_directory(&child, child_metadata.dev(), state)?;
                continue;
            }
            walk_directory(&child, directory_device, state)?;
            continue;
        }
        if child_metadata.nlink() > 1
            && !state
                .seen
                .files
                .insert((child_metadata.dev(), child_metadata.ino()))
        {
            continue;
        }
        state.walked_bytes = add_bytes(state.walked_bytes, allocated_bytes(&child_metadata)?)?;
    }
    return Ok(());
}

/// What:
/// `pub(crate) fn walk_operand(place, one_file_system, seen, whole_mounts) -> io::Result<Total>` answers a folder on its own
/// file system's tree,
/// adding the used bytes of every nested countable file-system root it meets instead of walking into it
/// and walking the entries of every foreign mount below it.
/// Why:
/// A folder that is not itself a file-system root can hold one below it,
/// so the walk of the small remaining part and the file system's count together answer in seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function walkOperand(place: Place, oneFileSystem: boolean, seen: SeenObjects): Total { ... }
/// ```
pub(crate) fn walk_operand(
    place: &Place,
    one_file_system: bool,
    seen: &mut SeenObjects,
    whole_mounts: &HashSet<PathBuf>,
    covered_mounts: &HashSet<PathBuf>,
) -> io::Result<Total> {
    let mut counted_devices: HashSet<u64> = HashSet::new();
    counted_devices.insert(place.device);
    let mut state: WalkState<'_> = WalkState {
        one_file_system,
        whole_mounts,
        covered_mounts,
        counted_devices,
        seen,
        walked_bytes: 0,
        filesystem_sources: Vec::new(),
    };
    walk_directory(&place.canonical, place.device, &mut state)?;
    let mut total_bytes: u64 = state.walked_bytes;
    for source in &state.filesystem_sources {
        total_bytes = add_bytes(total_bytes, source.used_bytes)?;
    }
    return Ok(Total {
        total_bytes,
        walked_bytes: state.walked_bytes,
        filesystem_sources: state.filesystem_sources,
    });
}

/// What:
/// `pub(super) fn walk_foreign_mounts(mounts, one_file_system, seen, whole_mounts, counted_devices) -> io::Result<Total>`
/// walks each foreign mount point below a root operand and counts the entries it finds there.
/// Why:
/// A root's `statvfs` count does not describe a foreign mount's merged or shared tree,
/// so the root answer walks those mounts while still keeping the fast file-system count for its own file system and for
/// countable nested mounts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function walkForeignMounts(mounts: string[], oneFileSystem: boolean, seen: SeenObjects, wholeMounts: Set<string>, countedDevices: Set<number>): Total { ... }
/// ```
pub(crate) fn walk_foreign_mounts(
    mounts: &[PathBuf],
    one_file_system: bool,
    seen: &mut SeenObjects,
    whole_mounts: &HashSet<PathBuf>,
    covered_mounts: &HashSet<PathBuf>,
    counted_devices: HashSet<u64>,
) -> io::Result<Total> {
    let mut state: WalkState<'_> = WalkState {
        one_file_system,
        whole_mounts,
        covered_mounts,
        counted_devices,
        seen,
        walked_bytes: 0,
        filesystem_sources: Vec::new(),
    };
    for mount in mounts {
        let metadata: fs::Metadata = fs::symlink_metadata(mount)?;
        if !metadata.is_dir() {
            continue;
        }
        walk_directory(mount, metadata.dev(), &mut state)?;
    }
    let mut total_bytes: u64 = state.walked_bytes;
    for source in &state.filesystem_sources {
        total_bytes = add_bytes(total_bytes, source.used_bytes)?;
    }
    return Ok(Total {
        total_bytes,
        walked_bytes: state.walked_bytes,
        filesystem_sources: state.filesystem_sources,
    });
}
