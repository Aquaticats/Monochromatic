//! What:
//! Computes a `du` total when a folder is a file-system root or holds one below it:
//! a root's own file system contributes its used bytes from `statvfs`,
//! each nested file-system root below contributes its used bytes,
//! and the remaining entries on the operand's own file system are walked and counted by allocated blocks.
//! Why:
//! A walk over the shared build folder took twenty minutes because it read hundreds of thousands of small files,
//! while the file system already knows how many bytes it holds.
//! The walk stays only for the part of the folder that is not itself a separate file system.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // filesystem-walk.ts
//! export function answerForFilesystemRoot(place, nested, oneFileSystem): Total
//! export function walkOperand(place, oneFileSystem, seen): Total
//! ```

/// Imports the file-system module for reading folders and file metadata.
use std::fs;

/// Imports `HashSet`,
/// the unordered set type whose sibling `BTreeSet` keeps order (not needed here) and `Vec` allows duplicates.
/// Why:
/// Hard links,
/// directories and nested devices are counted once by remembering their numbers.
use std::collections::HashSet;

/// Imports `io` for the error type a failed read answers with.
use std::io;

/// Imports `MetadataExt` for `.dev()` and `.blocks()`.
use std::os::unix::fs::MetadataExt;

/// Imports the owned path type.
use std::path::PathBuf;

/// Imports the helper that asks the system for a file system's used bytes.
use super::mount_points::{
    Place,
    used_bytes,
};

/// What:
/// `pub(crate) struct FilesystemSource` names one file system whose used bytes went into the answer,
/// and the mount point the reader can inspect.
/// Why:
/// The sentence on standard error names each file system and its size,
/// so the reader knows which part came from the file system rather than a walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FilesystemSource = { path: string; usedBytes: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FilesystemSource {
    /// The mount point path of that file system,
    /// as the system names it.
    pub path: PathBuf,
    /// The file system's used bytes from `statvfs`.
    pub used_bytes: u64,
}

/// What:
/// `pub(crate) struct Total` is one operand's answer:
/// the byte total to print,
/// how much of it came from a walk,
/// and which file systems contributed the rest.
/// Why:
/// The caller formats the total and builds the sentence that says where each part came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Total = { totalBytes: number; walkedBytes: number; filesystemSources: FilesystemSource[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Total {
    /// The whole answer in bytes.
    pub total_bytes: u64,
    /// The part counted by walking the operand's own file-system entries.
    pub walked_bytes: u64,
    /// The file systems whose used bytes were added.
    pub filesystem_sources: Vec<FilesystemSource>,
}

/// What:
/// `pub(crate) struct SeenObjects` remembers files and directories already met in one `du` invocation.
/// Why:
/// Hard links are counted once and a directory reached twice (for example through a bind mount of the same
/// file system) ends instead of looping or doubling its size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SeenObjects = { files: Set<string>; directories: Set<string> };
/// ```
#[derive(Debug)]
pub(crate) struct SeenObjects {
    /// Device and inode pairs of non-directory files already counted.
    files: HashSet<(u64, u64)>,
    /// Device and inode pairs of directories already walked.
    directories: HashSet<(u64, u64)>,
}

/// What:
/// `pub(crate) fn new_seen_objects() -> SeenObjects` starts an empty record for one invocation.
/// Why:
/// GNU `du` shares hard-link accounting across all its operands,
/// so the set lives in the caller and is lent to each operand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function newSeenObjects(): SeenObjects { return { files: new Set(), directories: new Set() }; }
/// ```
pub(crate) fn new_seen_objects() -> SeenObjects {
    return SeenObjects {
        files: HashSet::new(),
        directories: HashSet::new(),
    };
}

/// What:
/// `fn add_bytes(total: u64, addition: u64) -> io::Result<u64>` adds two byte counts and answers an error instead
/// of wrapping around past `u64`'s largest value.
/// Why:
/// A wrapped total would print a small size for a huge folder;
/// an error makes the caller let the real `du` run instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addBytes(total: bigint, addition: bigint): number { if (total + addition > MAX) throw ...; return Number(total + addition); }
/// ```
pub(super) fn add_bytes(
    total: u64,
    addition: u64,
) -> io::Result<u64> {
    return total
        .checked_add(addition)
        .ok_or_else(|| return io::Error::new(io::ErrorKind::InvalidData, "size total overflow"));
}

/// What:
/// `pub(super) fn allocated_bytes(metadata: &fs::Metadata) -> io::Result<u64>` reads the disk space one entry occupies:
/// its 512-byte block count times 512.
/// Why:
/// GNU `du` without `--apparent-size` reports allocated blocks,
/// which is the same accounting the file system's used count is made of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allocatedBytes = (metadata: Stats): number => metadata.blocks * 512;
/// ```
fn allocated_bytes(metadata: &fs::Metadata) -> io::Result<u64> {
    return metadata.blocks().checked_mul(512).ok_or_else(|| {
        return io::Error::new(io::ErrorKind::InvalidData, "allocated bytes overflow");
    });
}

/// What:
/// The walk of the entries on one file system and the nested file-system substitutions it meets.
/// Why:
/// Keeping it in a sibling keeps each file inside the crate's line bound.
mod directory_walk;

/// Re-exports the operand walk and the foreign-mount walk so the caller and the tests reach them through this module.
pub(crate) use directory_walk::{
    walk_foreign_mounts,
    walk_operand,
};

/// What:
/// `pub(crate) fn answer_for_filesystem_root(place, nested, foreign, one_file_system, seen, whole_mounts) -> io::Result<Total>`
/// answers a folder that is already the root of a countable file system without walking its own entries.
/// Why:
/// Its own file system's used bytes and each countable nested file system's used bytes replace those trees' walks,
/// while each foreign mount below is walked and its entries added unless `-x` excludes everything on another device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function answerForFilesystemRoot(place: Place, nested: string[], foreign: string[], oneFileSystem: boolean, seen: SeenObjects, wholeMounts: Set<string>): Total { ... }
/// ```
pub(crate) fn answer_for_filesystem_root(
    place: &Place,
    nested: &[PathBuf],
    foreign: &[PathBuf],
    one_file_system: bool,
    seen: &mut SeenObjects,
    whole_mounts: &HashSet<PathBuf>,
    covered_mounts: &HashSet<PathBuf>,
) -> io::Result<Total> {
    let root_used: u64 = used_bytes(&place.canonical)?;
    let mut total_bytes: u64 = root_used;
    let mut counted_devices: HashSet<u64> = HashSet::new();
    counted_devices.insert(place.device);
    let mut filesystem_sources: Vec<FilesystemSource> = Vec::new();
    filesystem_sources.push(FilesystemSource {
        path: place.canonical.clone(),
        used_bytes: root_used,
    });
    let mut walked_bytes: u64 = 0;

    if !one_file_system {
        for mount in nested {
            let metadata: fs::Metadata = fs::metadata(mount)?;
            if !metadata.is_dir() {
                continue;
            }
            if !counted_devices.insert(metadata.dev()) {
                continue;
            }
            let used: u64 = used_bytes(mount)?;
            total_bytes = add_bytes(total_bytes, used)?;
            filesystem_sources.push(FilesystemSource {
                path: mount.clone(),
                used_bytes: used,
            });
        }
        if !foreign.is_empty() {
            let foreign_total: Total = walk_foreign_mounts(
                foreign,
                one_file_system,
                seen,
                whole_mounts,
                covered_mounts,
                counted_devices,
            )?;
            total_bytes = add_bytes(total_bytes, foreign_total.total_bytes)?;
            walked_bytes = foreign_total.walked_bytes;
            filesystem_sources.extend(foreign_total.filesystem_sources);
        }
    }
    return Ok(Total {
        total_bytes,
        walked_bytes,
        filesystem_sources,
    });
}

/// What:
/// The unit tests of the directory walk's own accounting.
/// Why:
/// A hard link and a symbolic link are the two entries whose counted bytes differ from a plain file's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './filesystem-walk.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "filesystem_walk_tests.rs"]
mod tests;
