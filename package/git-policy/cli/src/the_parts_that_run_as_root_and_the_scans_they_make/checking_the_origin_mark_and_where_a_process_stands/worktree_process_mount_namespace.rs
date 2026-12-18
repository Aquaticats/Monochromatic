//! What:
//!  Whether a process this account may not look into stands where the worktree's path is not this worktree,
//!  read from the one file the kernel still answers about one.
//! Why:
//!   A program that hides its working folder (`PR_SET_DUMPABLE` 0) hides it from the account that owns it,
//!  and the kernel refuses its `cwd`,
//!  `root`,
//!  `exe`,
//!  `fd` and every `ns/` link as well
//!  (measured on this host,
//!  2026-11-30:
//!  each of those reads answers `EACCES`,
//!  and `/proc/<pid>/mountinfo`,
//!  `stat`,
//!  `status`,
//!  `comm` and `cmdline` are answered).
//!  So the mount table is the only answer left that is about where the process stands,
//!  and it is a fact rather than a guess:
//!  `proc_pid_mountinfo(5)` says a mount's number is "a unique ID for the mount (may be reused after `umount(2)`)",
//!  so two mounts that stand at once never share a number,
//!  two processes whose tables share a number share that mount,
//!  and two processes that share no number stand in mount namespaces of their own.
//!  Two namespaces are not by themselves two folders at this worktree's path:
//!  a namespace copied from this one holds every mount of it under a number of its own
//!  (`unshare --mount`),
//!  and the folder at this path is then this worktree all the same.
//!  So where no number is shared this rule compares the mount that covers the worktree's path in each table:
//!  the device that mount is on,
//!  which is field 3 of a mount-table line and is written `major:minor`,
//!  and the root within that filesystem,
//!  which is field 4.
//!  Those two are what names a folder:
//!  one filesystem and one directory in it.
//!  The same two in both tables mean the two paths reach one folder,
//!  and a folder this command reaches through another filesystem or another root is not this worktree.
//!  Measured 2026-12-01 on a rented machine,
//!  as a worktree on a file-backed pool and one on a btrfs subvolume,
//!  each read beside the table of a real copy of this command's mount namespace made by `unshare`:
//!  the tables share no mount number,
//!  their mount numbers differ,
//!  and the covering mounts name the same device and the same root,
//!  `0:43` and `/` on the pool and `0:49` and `/` on the subvolume.
//!  A namespace that mounts a tmpfs over the worktree's parent names another device there,
//!  `0:52`,
//!  which is the shape this rule answers "outside" on and the shape it was made for.
//!  The rule answers outside only on that fact:
//!  a table that cannot be read,
//!  that cannot be parsed,
//!  that cannot be matched,
//!  that shares a mount with this command's,
//!  or that reaches this worktree through the same device and root,
//!  leaves the worktree to the caller's other reading,
//!  which is the age of the process that keeps it.
//!  What the two fields cannot show is a namespace that mounts one filesystem's root at another point:
//!  the two tables would name the same device and the same root for two different folders,
//!  and the answer is "not outside",
//!  which keeps the worktree and loses nothing.
//!  A chroot is not a mount,
//!  so a process behind a root of its own shows this command's mounts and is kept,
//!  which is the open miss the module that calls this one names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! standsInItsOwnMountNamespace('/proc/4242', '/proc', '/home/me/repo/.claude/worktrees/one') // boolean
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    mount_holding,
    parse_mount_table,
};
use std::path::Path;

/// What:
///  Whether one byte is the newline that ends a mount-table line.
/// Why:
///  Splitting on the kernel's own separator gives one line per mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (byte) => byte === 0x0a
/// ```
fn is_line_end(byte: &u8) -> bool {
    return *byte == b'\n';
}

/// What:
///  Whether one byte is the space between two mount-table fields.
/// Why:
///  Splitting on the kernel's own separator gives one field per value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (byte) => byte === 0x20
/// ```
fn is_field_end(byte: &u8) -> bool {
    return *byte == b' ';
}

/// What:
///  Whether the process at `entry` stands where the worktree at `worktree` is not this worktree.
/// Why:
///   Every answer that is not a proof says no:
///  a mount table that cannot be read is a read the kernel refused,
///  not an answer,
///  and a table that shares a mount with this command's is the namespace this command stands in,
///  where the worktree is at the path the caller read.
///  A table that reaches this worktree through the same device and the same root is a copy of this command's
///  mount namespace,
///  where the folder at the path is this worktree.
///  A process that ended while it was being read is read as one standing in this command's namespace:
///  it cannot be working there any more,
///  so the caller's next reading has the last word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standsInItsOwnMountNamespace(entry, procRoot, worktree) // boolean
/// ```
pub(crate) fn stands_in_its_own_mount_namespace(
    entry: &Path,
    proc_root: &Path,
    worktree: &Path,
) -> bool {
    let Some(their_table) = the_table_the_kernel_wrote(entry.join("mountinfo").as_path()) else {
        return false;
    };
    // A process that ended under the read names a table the kernel no longer answers for, and one that is not there kept
    // nothing, so this is a refused read and never a proof.
    let Some(our_table) =
        the_table_the_kernel_wrote(proc_root.join("self").join("mountinfo").as_path())
    else {
        return false;
    };
    if their_table.mounts.is_empty() || our_table.mounts.is_empty() {
        return false;
    }
    if shares_a_mount(&their_table, &our_table) {
        return false;
    }
    // The two tables are two mount namespaces. Whether they are two namespaces of one machine's folders at this
    // path, or one namespace's copy, is what the mount covering the path says.
    return !the_same_folder_is_at_the_path(&their_table, &our_table, worktree);
}

/// What:
///  One mount table as the kernel wrote it:
///  the bytes it answered,
///  and every row of them.
/// Why:
///  The covering mount is chosen from the rows,
///  and the device that mount is on is a field this crate's parser does not keep,
///  so the bytes are kept beside the rows and read for that one field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenTable = { text: Uint8Array; mounts: MountFacts[] };
/// ```
pub(super) struct WrittenTable {
    /// The bytes the kernel answered,
    /// which the device is read from.
    text: Vec<u8>,
    /// Every row of the table,
    /// in file order.
    pub(super) mounts: Vec<MountFacts>,
}

/// What:
///  The table at `path`,
///  or nothing when the kernel refused it or a line of it says nothing.
/// Why:
///   A table read halfway is not the table:
///  `parse_mount_table` skips a line it does not know,
///  so the count of the mounts it answered is held against the count of the lines the file holds,
///  and a table that lost a line answers nothing rather than the mounts it happened to read.
///  Nothing is charged here for a file the kernel or another process may swap for a pipe:
///  the file is read through `plain_file`,
///  which opens without blocking and reads to a bound,
///  and the bound is the wrapper's own for a mount table of another namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theTableTheKernelWrote('/proc/4242/mountinfo') // { text, mounts } | undefined
/// ```
pub(super) fn the_table_the_kernel_wrote(table: &Path) -> Option<WrittenTable> {
    let bytes: Vec<u8> = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(
        table,
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::MOUNT_TABLE_LIMIT,
    )
    .ok()?;
    let mounts: Vec<MountFacts> = parse_mount_table(bytes.as_slice());
    let mut lines: usize = 0;
    for line in bytes.split(is_line_end) {
        if !line.is_empty() {
            lines += 1;
        }
    }
    if mounts.len() != lines {
        return None;
    }
    // What:     `WrittenTable { text, mounts }` builds the one value a caller compares, and the tail of a `return`
    //           means it is this function's answer.
    // Why:      The caller needs both: the rows to find the covering mount, and the bytes for the device.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { text: bytes, mounts };
    // ```
    return Some(WrittenTable {
        text: bytes,
        mounts,
    });
}

/// What:
///  Whether the two tables name one mount,
///  which is what one mount namespace looks like.
/// Why:
///   A mount's number is unique while the mount stands,
///  so one number in both tables is one mount both processes reach,
///  and that is the namespace this command stands in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shares = (a: WrittenTable, b: WrittenTable) => a.mounts.some((one) => b.mounts.some((two) => two.mountId === one.mountId));
/// ```
pub(super) fn shares_a_mount(
    one: &WrittenTable,
    other: &WrittenTable,
) -> bool {
    for mine in &one.mounts {
        for theirs in &other.mounts {
            if theirs.mount_id == mine.mount_id {
                return true;
            }
        }
    }
    return false;
}

/// What:
///  Whether the two tables reach one folder at `path`:
///  the mount covering that path in each,
///  by the device it is on and the root within that filesystem.
/// Why:
///   A namespace copied from this one holds every mount of it under a number of its own,
///  so no mount number puts the two tables together,
///  while the folder at the path is this worktree all the same.
///  The device and the root are what says so:
///  one filesystem,
///  and one directory in it.
///  A table that cannot be matched answers no,
///  because nothing is proved by a mount nobody found,
///  and the caller's other reading then has the last word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const same = (a, b, path) => {
///   const mine = mountHolding(a.mounts, path); const theirs = mountHolding(b.mounts, path);
///   return mine && theirs && mine.root === theirs.root && deviceOf(a.text, mine.mountId) === deviceOf(b.text, theirs.mountId);
/// };
/// ```
fn the_same_folder_is_at_the_path(
    theirs: &WrittenTable,
    ours: &WrittenTable,
    path: &Path,
) -> bool {
    let Some(their_mount) = mount_holding(theirs.mounts.as_slice(), path) else {
        return false;
    };
    let Some(our_mount) = mount_holding(ours.mounts.as_slice(), path) else {
        return false;
    };
    let (Some(their_device), Some(our_device)) = (
        the_device_of(theirs.text.as_slice(), their_mount.mount_id),
        the_device_of(ours.text.as_slice(), our_mount.mount_id),
    ) else {
        return false;
    };
    // What:     `their_mount.root == our_mount.root` compares the two directories within their filesystems, and
    //           `their_device == our_device` the two filesystems, both as the kernel spelled them.
    // Why:      The same filesystem and the same directory in it is one folder, whichever namespace names it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return theirMount.root === ourMount.root && theirDevice === ourDevice;
    // ```
    return their_mount.root == our_mount.root && their_device == our_device;
}

/// What:
///  The device the kernel writes for the mount numbered `mount_id`,
///  as field 3 of its line (`major:minor`),
///  or nothing when the table holds no line for that number.
/// Why:
///   The device is one of the two fields that name a folder,
///  and this crate's mount-table parser keeps the mount point,
///  the root and the options rather than the device,
///  so the one field is read back from the same bytes the rows came from.
///  Only the third field of a line is read:
///  the number is unique in one table,
///  so the line it names is the mount the caller asked about,
///  and two tables of one kernel spell one device one way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deviceOf = (text: Uint8Array, id: number) => text.split('\n').map((line) => line.split(' ')).find((fields) => Number(fields[0]) === id)?.[2];
/// ```
fn the_device_of(
    text: &[u8],
    mount_id: u64,
) -> Option<Vec<u8>> {
    for line in text.split(is_line_end) {
        let mut fields = line.split(is_field_end);
        let Some(numbered) = fields.next() else {
            continue;
        };
        if String::from_utf8_lossy(numbered).parse::<u64>().ok() != Some(mount_id) {
            continue;
        }
        // What:     `fields.nth(1)` skips the parent's number, which is the field before the device, and answers the
        //           field after it, and the tail of a `return` hands that field back.
        // Why:      The device is the third field of the line the loop matched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return fields[2];
        // ```
        return match fields.nth(1) {
            Some(device) => Some(device.to_vec()),
            None => None,
        };
    }
    return None;
}

/// Process look controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_process_mount_namespace_tests.rs"]
mod tests;
