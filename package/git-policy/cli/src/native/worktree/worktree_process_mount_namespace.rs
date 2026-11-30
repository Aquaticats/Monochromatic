//! What:
//!  Whether a process this account may not look into stands in a mount namespace of its own,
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
//!  and two processes that share no number stand in namespaces of their own.
//!  A process in another mount namespace names a different folder at this worktree's path,
//!  because a directory is reached through a mount and its place in it,
//!  so nothing it does can be inside this worktree.
//!  The rule answers outside only on that fact:
//!  a table that cannot be read,
//!  that cannot be parsed,
//!  or that shares a mount with this command's leaves the worktree to the caller's other reading,
//!  which is the age of the process that keeps it.
//!  A chroot is not a mount,
//!  so a process behind a root of its own shows this command's mounts and is kept,
//!  which is the open miss the module that calls this one names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! standsInItsOwnMountNamespace('/proc/4242', '/proc') // boolean
//! ```

use crate::fs_mount_options::parse_mount_table;
use std::path::Path;

/// What:
///  Whether the process at `entry` stands where this command's worktree path does not lead to this worktree.
/// Why:
///   Every answer that is not a proof says no:
///  a mount table that cannot be read is a read the kernel refused,
///  not an answer,
///  and a table that shares a mount with this command's is the namespace this command stands in,
///  where the worktree is at the path the caller read.
///  A process that ended while it was being read is read as one standing in this command's namespace:
///  it cannot be working there any more,
///  so the caller's next reading has the last word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// standsInItsOwnMountNamespace(entry, procRoot) // boolean
/// ```
pub(crate) fn stands_in_its_own_mount_namespace(
    entry: &Path,
    proc_root: &Path,
) -> bool {
    let Some(their_table) = mount_numbers_of(entry.join("mountinfo").as_path()) else {
        return false;
    };
    // A process that ended under the read names a table the kernel no longer answers for, and one that is not there kept
    // nothing, so this is a refused read and never a proof.
    let Some(our_numbers) = mount_numbers_of(proc_root.join("self").join("mountinfo").as_path())
    else {
        return false;
    };
    if their_table.is_empty() || our_numbers.is_empty() {
        return false;
    }
    return !their_table.iter().any(|number| {
        return our_numbers.contains(number);
    });
}

/// What:
///  The numbers of every mount a process's table names,
///  or nothing when the kernel refused the table or a line of it says nothing.
/// Why:
///   The numbers are what two processes' namespaces can be compared by,
///  and a table read halfway is not the table:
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
/// mountNumbersOf('/proc/4242/mountinfo') // [30, 299, ...] | undefined
/// ```
fn mount_numbers_of(table: &Path) -> Option<Vec<u64>> {
    let bytes: Vec<u8> =
        crate::plain_file::read_plain_file(table, crate::plain_file::MOUNT_TABLE_LIMIT).ok()?;
    let mounts: Vec<crate::fs_mount_options::MountFacts> = parse_mount_table(bytes.as_slice());
    let lines: usize = bytes
        .split(|byte| return *byte == b'\n')
        .filter(|line| return !line.is_empty())
        .count();
    if mounts.len() != lines {
        return None;
    }
    return Some(mounts.iter().map(|mount| return mount.mount_id).collect());
}

/// Process look controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_process_mount_namespace_tests.rs"]
mod tests;
