//! What:
//!  The deterministic,
//! parent-first list of entries a copy transfers,
//!  read without following symbolic links,
//!  and the application of the retained permission bits to a staged copy.
//! Why:
//!  The stage and the source are compared entry by entry,
//!  so both sides must enumerate in the same order and classify the same way.
//!  Sockets,
//! FIFOs and device nodes stop the walk before any of them is opened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entries = await collectEntryManifest({ root, selectedRoots, excludedRoots });
//! await applyEntryModes({ root: stageRoot, entries });
//! ```

use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_ceiling::CopyCeiling;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    raw_failure_of,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_other_file_systems::{
    FileSystemReads,
    ThisMachinesFileSystems,
    Verdict,
    device_of,
    device_of_entry,
    leaves_out_another_file_system,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_prune::Prune;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::{
    by_repository_path_order,
    filesystem_path,
    join_repository_path,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_vanished_entry::{
    lstat_or_absent,
    names_or_absent,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The permission and special-mode bits the copy contract retains.
/// Why:
///   Only these bits are compared and applied;
/// file-type bits are never copied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERMISSION_BITS = 0o7777;
/// ```
#[cfg(unix)]
const PERMISSION_BITS: u32 = 0o7777;

/// What:
///  The kind of one copied entry.
/// Why:
///   Each kind is copied,
/// compared and modified differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorktreeCopyEntryKind = 'directory' | 'file' | 'symlink';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum EntryKind {
    /// A directory,
    /// recreated rather than copied.
    Directory,
    /// A regular file,
    /// copied byte for byte.
    File,
    /// A symbolic link,
    /// recreated with its exact target text.
    Symlink,
}

/// What:
///  One entry of a manifest:
/// its kind,
/// its retained mode and its repository path.
/// Why:
///   A manifest is compared with another manifest entry by entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorktreeCopyEntry = { kind: WorktreeCopyEntryKind; mode: number; relativePath: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WorktreeCopyEntry {
    /// Copy kind of the entry.
    pub kind: EntryKind,
    /// Retained permission bits;
    ///  zero where the platform has no such bits.
    pub mode: u32,
    /// Slash-separated repository path,
    /// as the bytes the filesystem listed.
    pub relative_path: Vec<u8>,
}

/// What:
///  One pending walk item:
/// its native path and its repository path.
/// Why:
///   The walk keeps both,
/// because exclusion works on native paths and output on repository paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WalkItem = { filesystemPath: string; relativePath: string };
/// ```
struct WalkItem {
    /// Native path under the walked root.
    filesystem_path: PathBuf,
    /// Repository path retained in the manifest.
    relative_path: Vec<u8>,
}

/// What:
///  The ignored entries a walk left out,
/// by why.
/// Why:
///   A copy cannot hold what another checkout cannot read,
/// cannot hold a socket,
/// a named pipe or a device node,
/// and does not read what another file system was mounted over;
/// the walk names each of them so one line can say what the new worktree lacks,
/// and no two kinds share a sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LeftOut = { unreadable: Uint8Array[]; uncopiable: Uint8Array[]; otherFileSystem: Uint8Array[]; mountTableUnreadable: Uint8Array[] };
/// ```
#[derive(Debug, Default)]
pub struct LeftOut {
    /// The entries the running user cannot read.
    pub unreadable: Vec<Vec<u8>>,
    /// The entries of a kind no copy of a checkout can hold:
    /// sockets,
    /// FIFOs and device nodes.
    pub uncopiable: Vec<Vec<u8>>,
    /// The entries that stand on a file system other than the walked root's own,
    /// such as the mount point of another dataset inside a checkout.
    pub(crate) other_file_system: Vec<Vec<u8>>,
    /// The entries the walk left out because this machine's mount table could not be read,
    /// so it could not tell whether they stand on another file system than the walked root's own.
    pub(crate) mount_table_unreadable: Vec<Vec<u8>>,
}

/// What:
///  The copy kind of one no-follow filesystem entry,
///  or nothing for a socket,
/// FIFO or device node.
/// Why:
///   Only three kinds can be copied;
/// anything else is left out of the walk before it is opened,
/// because a socket,
/// a named pipe and a device node belong to one running system and mean nothing in another worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryKind({ stats }): WorktreeCopyEntryKind | undefined;
/// ```
fn entry_kind(file_type: std::fs::FileType) -> Option<EntryKind> {
    // `if` chains keep each supported kind next to its name; the last branch answers that nothing can hold it.
    if file_type.is_dir() {
        return Some(EntryKind::Directory);
    }
    if file_type.is_file() {
        return Some(EntryKind::File);
    }
    if file_type.is_symlink() {
        return Some(EntryKind::Symlink);
    }
    return None;
}

/// What:
///  The permission bits of one no-follow entry,
/// as the copy contract retains them.
/// Why:
///   The mode is read from the entry itself,
/// never from what a symbolic link points to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stats.mode & 0o7777
/// ```
#[cfg(unix)]
pub fn retained_mode(metadata: &std::fs::Metadata) -> u32 {
    use std::os::unix::fs::MetadataExt;
    return metadata.mode() & PERMISSION_BITS;
}

/// What:
///  The permission bits of one entry on a platform without Unix mode bits.
/// Why:
///   The copy is Unix-only in this lane;
/// the zero mode keeps non-Unix builds compiling without claiming the mode parity the incumbent provides there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stats.mode & 0o7777
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub fn retained_mode(_metadata: &std::fs::Metadata) -> u32 {
    return 0;
}

/// What:
///  Whether the running user can read an entry that the walk found,
/// as a file or as a directory to list.
/// Why:
///   A file or directory the user cannot read (a root-owned log in a dependency tree) cannot be part of a copy a user
///  makes,
/// so the walk leaves it out and says so instead of failing the whole copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await access(path, directory ? R_OK | X_OK : R_OK).then(() => true, () => false)
/// ```
#[cfg(unix)]
fn readable_by_user(
    path: &Path,
    kind: EntryKind,
) -> bool {
    use std::os::unix::ffi::OsStrExt;
    if kind == EntryKind::Symlink {
        return true;
    }
    let Ok(name) = std::ffi::CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    let mode: libc::c_int = if kind == EntryKind::Directory {
        libc::R_OK | libc::X_OK
    } else {
        libc::R_OK
    };
    // SAFETY: `name` is a NUL-terminated string that outlives the call, and `access` only reads it.
    return unsafe { libc::access(name.as_ptr(), mode) } == 0;
}

/// What:
///  Every entry is readable on a platform without Unix permission checks in this lane.
/// Why:
///   Keeps the walk identical on every platform;
/// a refused open then fails the copy as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// true
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
fn readable_by_user(
    _path: &Path,
    _kind: EntryKind,
) -> bool {
    return true;
}

/// What:
///  The complete manifest of a set of selected roots,
/// parent before child,
/// in JavaScript sort order.
/// Why:
///   A deterministic order makes the stage,
/// the comparison and the journal reproducible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function collectEntryManifest({ root, selectedRoots, excludedRoots }): Promise<readonly WorktreeCopyEntry[]>;
/// ```
pub fn collect_entry_manifest(
    root: &Path,
    selected_roots: &[Vec<u8>],
    excluded_roots: &[PathBuf],
) -> Result<Vec<WorktreeCopyEntry>, WorktreeCopyError> {
    let mut left_out: LeftOut = LeftOut::default();
    return collect_pruned_manifest(
        root,
        selected_roots,
        excluded_roots,
        Prune::Never,
        &mut left_out,
        &CopyCeiling::unbounded(),
    );
}

/// What:
///  The manifest of a set of selected roots under a leave-out rule,
/// with the entries it left out and why.
/// Why:
///   A copy from a main checkout leaves out caches and other checkouts,
/// and never fails over an entry the user cannot read or one no worktree can hold;
/// the caller reports those so the person sees what the new worktree lacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function collectPrunedManifest({ root, selectedRoots, excludedRoots, prune, leftOut }): Promise<readonly WorktreeCopyEntry[]>;
/// ```
pub fn collect_pruned_manifest(
    root: &Path,
    selected_roots: &[Vec<u8>],
    excluded_roots: &[PathBuf],
    prune: Prune,
    left_out: &mut LeftOut,
    ceiling: &CopyCeiling,
) -> Result<Vec<WorktreeCopyEntry>, WorktreeCopyError> {
    // The walked root's own file system is read once: every entry of the walk is compared with it, so a mount point inside
    //  the tree is left out whole and a checkout of another file system costs the copy nothing of that file system's.
    let own_device: Option<u64> = device_of(root);
    // The mount table is read on the first entry that answers another device number, and never for a checkout whose
    //  ignored files are all its own.
    let mut reads: ThisMachinesFileSystems = ThisMachinesFileSystems::default();
    return collect_manifest_on(
        root,
        selected_roots,
        excluded_roots,
        prune,
        left_out,
        ceiling,
        own_device,
        &mut reads,
    );
}

/// What:
///  The manifest of a walk whose root's file system is stated,
/// with the entries it left out and why.
/// Why:
///   One walk answers for the copy,
/// the settling pass and the comparison,
///  so the leave-out rule of another file system is written once;
/// stating the root's file system lets a control hold both arms of that rule on one machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// collectManifestOn({ root, selectedRoots, excludedRoots, prune, leftOut, ceiling, ownDevice, reads })
/// ```
pub(crate) fn collect_manifest_on(
    root: &Path,
    selected_roots: &[Vec<u8>],
    excluded_roots: &[PathBuf],
    prune: Prune,
    left_out: &mut LeftOut,
    ceiling: &CopyCeiling,
    own_device: Option<u64>,
    reads: &mut dyn FileSystemReads,
) -> Result<Vec<WorktreeCopyEntry>, WorktreeCopyError> {
    // The stack is filled in reverse so the lexically first root is popped first.
    let mut pending: Vec<WalkItem> = Vec::new();
    for relative_path in selected_roots.iter().rev() {
        pending.push(WalkItem {
            filesystem_path: filesystem_path(root, relative_path.as_slice())?,
            relative_path: relative_path.clone(),
        });
    }
    let mut entries: Vec<WorktreeCopyEntry> = Vec::new();
    while let Some(item) = pending.pop() {
        // The walk is one increment per entry, so the first entry past the ceiling a command holds for a copy it did not
        //  start stops it rather than the size of the checkout.
        if ceiling.reached() {
            return Err(ceiling.stopped_error());
        }
        if lies_within_any(item.filesystem_path.as_path(), excluded_roots)
            || prune.skips_path(item.relative_path.as_slice())
        {
            continue;
        }
        // An entry the source removed since the listing has nothing left to copy, and the copy contract leaves exactly
        //  that out of the manifest rather than ending the add (SPEC, "Linked-worktree ignored-state synchronization").
        let Some(metadata) = lstat_or_absent(item.filesystem_path.as_path())? else {
            continue;
        };
        if prune.skips_cargo_build_folder(
            root,
            item.relative_path.as_slice(),
            metadata.file_type().is_dir(),
        ) {
            continue;
        }
        // An entry on another file system than the walk's root is left out whole, with no entry of its own: a mount point
        //  inside a checkout holds what that other file system holds, and no worktree builds anything from it.
        //  An entry the walk could not place is left out too, and named as one it could not tell about.
        let verdict: Verdict = leaves_out_another_file_system(
            root,
            own_device,
            item.filesystem_path.as_path(),
            device_of_entry(&metadata),
            reads,
        );
        if verdict == Verdict::AnotherFileSystem {
            left_out.other_file_system.push(item.relative_path.clone());
            continue;
        }
        if verdict == Verdict::MountTableUnreadable {
            left_out
                .mount_table_unreadable
                .push(item.relative_path.clone());
            continue;
        }
        let Some(kind) = entry_kind(metadata.file_type()) else {
            left_out.uncopiable.push(item.relative_path.clone());
            continue;
        };
        if !readable_by_user(item.filesystem_path.as_path(), kind) {
            left_out.unreadable.push(item.relative_path.clone());
            continue;
        }
        if kind != EntryKind::Directory {
            entries.push(WorktreeCopyEntry {
                kind,
                mode: retained_mode(&metadata),
                relative_path: item.relative_path.clone(),
            });
            continue;
        }
        // The listing is read before the directory is recorded, so a directory its owner removes while the walk runs
        //  contributes neither an entry nor children.
        let Some(mut names) = names_or_absent(item.filesystem_path.as_path())? else {
            continue;
        };
        // A directory that is a checkout of its own is left out whole, with no entry of its own.
        if prune.skips_checkout(names.as_slice()) {
            continue;
        }
        entries.push(WorktreeCopyEntry {
            kind,
            mode: retained_mode(&metadata),
            relative_path: item.relative_path.clone(),
        });
        names.sort_by(by_repository_path_order);
        for name in names.iter().rev() {
            let child_relative: Vec<u8> =
                join_repository_path(item.relative_path.as_slice(), name.as_slice());
            pending.push(WalkItem {
                filesystem_path: filesystem_path(root, child_relative.as_slice())?,
                relative_path: child_relative,
            });
        }
    }
    return Ok(entries);
}

/// What:
///  The identity of a regular file's content as the filesystem reports it:
/// size,
/// modification time,
/// change time and inode.
/// Why:
///   A cloned file shares its data blocks with the source,
/// so equal stamps before and after the clone and again at the
///  end of the copy prove the source did not change in between without reading a byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileStamp = { size: number; mtimeNs: bigint; ctimeNs: bigint; inode: bigint };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FileStamp {
    /// Size in bytes.
    pub size: u64,
    /// Modification time,
    /// seconds and nanoseconds.
    pub modified: (i64, i64),
    /// Change time,
    /// seconds and nanoseconds;
    /// no program can set it,
    /// so a write always moves it.
    pub changed: (i64, i64),
    /// Inode number,
    /// so a replacement by rename is a difference.
    pub inode: u64,
}

/// What:
///  The stamp of one no-follow entry,
/// or nothing on a platform that reports no change time.
/// Why:
///   Without a stamp the caller compares bytes,
/// which is always correct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stampOf(await lstat(path))
/// ```
#[cfg(unix)]
pub fn stamp_of(metadata: &std::fs::Metadata) -> Option<FileStamp> {
    use std::os::unix::fs::MetadataExt;
    return Some(FileStamp {
        size: metadata.len(),
        modified: (metadata.mtime(), metadata.mtime_nsec()),
        changed: (metadata.ctime(), metadata.ctime_nsec()),
        inode: metadata.ino(),
    });
}

/// What:
///  No stamp on a platform without a change time,
/// so every cloned file is compared byte for byte.
/// Why:
///   Keeps the call sites identical on every platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// undefined
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub fn stamp_of(_metadata: &std::fs::Metadata) -> Option<FileStamp> {
    return None;
}

/// What:
///  Whether a path is at or below any of the roots.
/// Why:
///   Excluded roots,
/// such as registered worktrees and the stage,
/// are never walked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// roots.some((root) => path.startsWith(root))
/// ```
fn lies_within_any(
    path: &Path,
    roots: &[PathBuf],
) -> bool {
    for root in roots {
        if path.starts_with(root.as_path()) {
            return true;
        }
    }
    return false;
}

/// What:
///  Give one staged entry the mode its manifest entry recorded.
/// Why:
///   Modes are applied after the content so a restrictive mode cannot stop the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// chmodSync(join(root, entry.relativePath), entry.mode)
/// ```
#[cfg(unix)]
fn set_entry_mode(
    root: &Path,
    entry: &WorktreeCopyEntry,
) -> Result<(), WorktreeCopyError> {
    use std::os::unix::fs::PermissionsExt;
    let path: PathBuf = filesystem_path(root, entry.relative_path.as_slice())?;
    return std::fs::set_permissions(path.as_path(), std::fs::Permissions::from_mode(entry.mode))
        .map_err(raw_failure_of);
}

/// What:
///  Applies each staged entry's retained mode,
/// files first and then directories deepest first,
///  leaving the modes of the entries a copy kept as it found them.
/// Why:
///   A restrictive directory mode would block changes to its children,
/// so directories change last;
/// an entry the worktree itself wrote is kept as the worktree holds it,
/// so its mode is not the stage's to set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function applyEntryModes({ root, entries, kept }): Promise<void>;
/// ```
#[cfg(unix)]
pub fn apply_entry_modes(
    root: &Path,
    entries: &[WorktreeCopyEntry],
    kept: &[Vec<u8>],
) -> Result<(), WorktreeCopyError> {
    // Files first, in manifest order; then directories, deepest first, so a directory is made restrictive after its content.
    for entry in entries {
        if entry.kind == EntryKind::File && !kept.contains(&entry.relative_path) {
            set_entry_mode(root, entry)?;
        }
    }
    for entry in entries.iter().rev() {
        if entry.kind == EntryKind::Directory {
            set_entry_mode(root, entry)?;
        }
    }
    return Ok(());
}

/// What:
///  Applies modes on a platform without Unix mode bits,
/// which leaves them untouched.
/// Why:
///   Keeps the call sites identical on every platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function applyEntryModes({ root, entries, kept }): Promise<void>;
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub fn apply_entry_modes(
    _root: &Path,
    _entries: &[WorktreeCopyEntry],
    _kept: &[Vec<u8>],
) -> Result<(), WorktreeCopyError> {
    return Ok(());
}

/// Manifest controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_manifest_tests.rs"]
mod tests;
