//! What:
//!  Whether one entry of a source worktree stands on the file system the worktree itself is on,
//!  the reading of an entry's file system,
//!  and the mounts and file system kinds that answer rests on.
//! Why:
//!  A checkout can hold a directory that another file system is mounted on,
//!  and whatever that file system holds is no part of the checkout's own state:
//!  on 2026-11-29 the main checkout held `package/vm-builder/cli/output/`,
//!  the mount point of another dataset,
//!  with one disk image of 3,966,238,720 bytes in it,
//!  and every ignored-state copy read and wrote that whole image
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "What was found").
//!  A copy stays on the checkout's own file system,
//!  so a mount point inside a checkout is left out whole and said in one line,
//!  and a worktree added from that checkout costs what the checkout itself costs.
//!  The question is what a reflink can share data blocks with,
//!  which is not the device number alone:
//!  a nested btrfs subvolume has a device number of its own and a clone still crosses it,
//!  and an overlay whose layers lie on two file systems reports a layer's device number for a file
//!  while the copy would read that file as the checkout's own
//!  (`worktree_clone_domain.rs` answers the same question for the clone rung).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const own = fileSystemOf(sourceRoot);
//! if (leavesOut(own, fileSystemOf(entry))) continue;
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
};
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    mount_holding,
    the_mount_rows_on_this_machine,
};
use std::path::Path;

/// What:
///  The identifier of the file system one path stands on,
///  as the kernel reports it,
///  or nothing where the platform or a refused lookup cannot say.
/// Why:
///   Two paths on one superblock answer the same number,
///  so a walk of a checkout settles its ordinary entries with one comparison per entry,
///  and a path nothing can be read about is never taken for another file system's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceOf(path: string): bigint | undefined {
///   try { return BigInt(statSync(path, { bigint: true }).dev); } catch { return undefined; }
/// }
/// ```
#[cfg(unix)]
pub(crate) fn device_of(path: &Path) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    // A symbolic link is not followed: the link itself is an entry of the directory that holds it.
    let metadata: std::fs::Metadata = std::fs::symlink_metadata(path).ok()?;
    return Some(metadata.dev());
}

/// What:
///  No file system number on a platform this lane does not read one on.
/// Why:
///   The copy walks the same entries everywhere,
///  and a platform that cannot answer leaves every entry in the manifest rather than inventing a rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceOf(path: string): bigint | undefined { return undefined; }
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub(crate) fn device_of(_path: &Path) -> Option<u64> {
    return None;
}

/// What:
///  The file system number of one entry the walk has already read,
///  or nothing where the platform reports none.
/// Why:
///   The walk reads each entry's metadata anyway,
///  so settling the ordinary entry costs no second lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceOfEntry(metadata: Stats): bigint | undefined { return metadata.dev; }
/// ```
#[cfg(unix)]
pub(crate) fn device_of_entry(metadata: &std::fs::Metadata) -> Option<u64> {
    use std::os::unix::fs::MetadataExt;
    return Some(metadata.dev());
}

/// What:
///  No file system number from an entry on a platform this lane does not read one on.
/// Why:
///   Keeps the walk's one call site identical on every platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deviceOfEntry(metadata: Stats): bigint | undefined { return undefined; }
/// ```
// UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
#[cfg(not(unix))]
pub(crate) fn device_of_entry(_metadata: &std::fs::Metadata) -> Option<u64> {
    return None;
}

/// What:
///  What a walk asks about a file system:
///  the mount a path is in and the kind of file system that mount holds.
/// Why:
///   The decision is about mounts and kinds and not about one number,
///  and a control of it must be able to state a btrfs subvolume or an overlay on a machine that has neither,
///  so the reading is asked through this trait and the decision knows nothing else
///  (the same shape `unclonable_filesystem_asked` takes in `worktree_clone_domain.rs`).
///  A reader keeps the mount table across the walk:
///  reading it once per entry would read the kernel's table once per entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface FileSystemReads { mountOf(path: string): MountFacts | undefined; kindOf(path: string): FilesystemKind | undefined }
/// ```
pub(crate) trait FileSystemReads {
    /// The mount row that holds a path,
    /// or nothing when the table cannot be read.
    fn mount_of(
        &mut self,
        path: &Path,
    ) -> Option<MountFacts>;
    /// The kind of file system that holds a path,
    /// or nothing when it cannot be read.
    fn kind_of(
        &mut self,
        path: &Path,
    ) -> Option<FilesystemKind>;
}

/// What:
///  This machine's answer,
///  with the mount table read on the first question and kept for the rest of the walk.
/// Why:
///   A walk asks about a mount only for an entry that answers another device number,
///  and the table is read on that first question rather than before the walk,
///  so a checkout whose ignored files are all its own reads no table at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ThisMachinesFileSystems implements FileSystemReads { #table?: MountFacts[]; mountOf(p) { this.#table ??= parseMountinfo(readFileSync('/proc/self/mountinfo')); return mountHolding(this.#table, p); } kindOf(p) { return kindFromStatfs(p); } }
/// ```
#[derive(Debug, Default)]
pub(crate) struct ThisMachinesFileSystems {
    /// The kernel's mount table,
    /// read once for the walk.
    table: Option<Vec<MountFacts>>,
}

impl FileSystemReads for ThisMachinesFileSystems {
    fn mount_of(
        &mut self,
        path: &Path,
    ) -> Option<MountFacts> {
        // The table is read on the first question and kept for the rest of the walk.
        let rows: &Vec<MountFacts> = self
            .table
            .get_or_insert_with(the_mount_rows_on_this_machine);
        return mount_holding(rows.as_slice(), path).cloned();
    }

    fn kind_of(
        &mut self,
        path: &Path,
    ) -> Option<FilesystemKind> {
        return filesystem_kind(path).ok();
    }
}

/// What:
///  What the decision knows about one side of it:
///  the mount that holds the path and the kind of file system behind that mount.
/// Why:
///   A clone crosses a btrfs filesystem's subvolumes and stays inside one ZFS dataset,
///  so which of those two questions names the file system decides the answer,
///  and a side that could not be read proves nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileSystemSide = { mount?: MountFacts; kind?: FilesystemKind };
/// ```
pub(crate) struct FileSystemSide {
    /// The mount row holding the path.
    pub mount: Option<MountFacts>,
    /// The kind of file system behind that mount.
    pub kind: Option<FilesystemKind>,
}

/// What:
///  The rule's answer for one entry.
/// Why:
///   The walk leaves out what it may not read behind,
///  and it says a different sentence when it could not tell from when it knew:
///  a person told "another file system" about an entry the wrapper never proved to be one
///  has been told something untrue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Verdict = 'copy' | 'anotherFileSystem' | 'mountTableUnreadable';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Verdict {
    /// The entry is the checkout's own,
    /// or a reflink reaches it:
    /// copy it.
    Copy,
    /// The entry stands on another file system than the checkout's:
    /// leave it out.
    AnotherFileSystem,
    /// The mount table could not be read,
    /// so the wrapper cannot tell:
    /// leave it out.
    MountTableUnreadable,
}

/// What:
///  Whether an entry is left out of the copy,
///  and why,
///  from the entry's own file system number and the checkout's.
/// Why:
///   One superblock is the answer for every ordinary entry and for a bind mount of the same file system,
///  and it costs one comparison of two numbers the walk already holds;
///  only an entry that answers a different number is asked about further,
///  so a checkout whose ignored files are all its own pays nothing for the rule.
///  An entry whose number cannot be read is copied:
///  nothing was proven about it,
///  a copy of it is always correct,
///  and leaving out every entry of a root that cannot be read would empty the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leavesOutAnotherFileSystem({ ownRoot, ownDevice, entryPath, entryDevice, reads }): Verdict;
/// ```
pub(crate) fn leaves_out_another_file_system(
    own_root: &Path,
    own_device: Option<u64>,
    entry_path: &Path,
    entry_device: Option<u64>,
    reads: &mut dyn FileSystemReads,
) -> Verdict {
    let (Some(own), Some(entry)) = (own_device, entry_device) else {
        return Verdict::Copy;
    };
    if own == entry {
        return Verdict::Copy;
    }
    // Two numbers: the mounts and the kinds decide, and a side that cannot be read is not a file system proven foreign.
    let own_side: FileSystemSide = read_side(own_root, reads);
    let entry_side: FileSystemSide = read_side(entry_path, reads);
    return decide(own_side, entry_side);
}

/// What:
///  The mount and the kind of one path,
///  as the reads answer them.
/// Why:
///   Both sides of the decision are read the same way,
///  so a control that states one side states it through the same two questions the machine answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readSide = (path, reads) => ({ mount: reads.mountOf(path), kind: reads.kindOf(path) });
/// ```
fn read_side(
    path: &Path,
    reads: &mut dyn FileSystemReads,
) -> FileSystemSide {
    return FileSystemSide {
        mount: reads.mount_of(path),
        kind: reads.kind_of(path),
    };
}

/// What:
///  Whether two sides are one file system the copy may read,
///  from the two mounts and the two kinds.
/// Why:
///   One mount holds both sides for every object of an overlay
///  and for a nested btrfs subvolume nobody mounted at a point of its own,
///  and those are the checkout's own files whatever device number they answer;
///  two mounts are still one btrfs file system,
///  whose clone crosses its subvolumes,
///  and the mount table names it by one source for all of them;
///  every other pair is two file systems,
///  because a reflink shares data blocks inside one superblock and no further.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decide = (own, entry) => !own.mount || !entry.mount ? 'mountTableUnreadable'
///   : own.mount.id === entry.mount.id ? 'copy'
///   : own.kind === 'btrfs' && entry.kind === 'btrfs' && own.mount.source === entry.mount.source ? 'copy'
///   : 'anotherFileSystem';
/// ```
fn decide(
    own: FileSystemSide,
    entry: FileSystemSide,
) -> Verdict {
    let (Some(own_mount), Some(entry_mount)) = (own.mount, entry.mount) else {
        return Verdict::MountTableUnreadable;
    };
    if own_mount.mount_id == entry_mount.mount_id {
        return Verdict::Copy;
    }
    let (Some(own_kind), Some(entry_kind)) = (own.kind, entry.kind) else {
        return Verdict::MountTableUnreadable;
    };
    // A btrfs clone crosses the subvolumes of one filesystem, and every mount of one filesystem names one source.
    if own_kind == FilesystemKind::Btrfs
        && entry_kind == FilesystemKind::Btrfs
        && own_mount.source == entry_mount.source
    {
        return Verdict::Copy;
    }
    return Verdict::AnotherFileSystem;
}

/// Controls of the file system reading stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_other_file_systems_tests.rs"]
mod tests;
