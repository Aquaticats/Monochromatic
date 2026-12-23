//! What:
//!  One mount table as the kernel wrote it,
//!  and whether two tables share a mount.
//! Why:
//!  A process of this account that holds a mount in another namespace
//!  is found by comparing that namespace's mount table with this command's:
//!  a mount's number is "a unique ID for the mount (may be reused after `umount(2)`)"
//!  (`proc_pid_mountinfo(5)`),
//!  so two mounts that stand at once never share a number,
//!  and a number in both tables is one mount both processes reach.
//!  The process walk keeps no hidden process by its mount table:
//!  a hidden process keeps a worktree only on readable evidence,
//!  and this read serves the add's question whether a holder stands in another mount namespace.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const shares = (a, b) => a.mounts.some((one) => b.mounts.some((two) => two.mountId === one.mountId));
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::{
    MountFacts,
    parse_mount_table,
};
/// The shared answer for the line-feed byte.
use crate::waits_logs_names_and_checksums_used_everywhere::answering_the_byte_questions_a_scan_of_git_output_asks::the_bytes_that_separate_lines_paths_and_words::is_line_feed_byte;
use std::path::Path;

/// What:
///  One mount table as the kernel wrote it:
///  every row of it.
/// Why:
///  The caller compares the mount numbers of two tables,
///  and the rows are what that comparison reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WrittenTable = { mounts: MountFacts[] };
/// ```
pub(super) struct WrittenTable {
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
/// theTableTheKernelWrote('/proc/4242/mountinfo') // { mounts } | undefined
/// ```
pub(super) fn the_table_the_kernel_wrote(table: &Path) -> Option<WrittenTable> {
    let bytes: Vec<u8> = crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file(
        table,
        crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::MOUNT_TABLE_LIMIT,
    )
    .ok()?;
    let mounts: Vec<MountFacts> = parse_mount_table(bytes.as_slice());
    let mut lines: usize = 0;
    for line in bytes.split(is_line_feed_byte) {
        if !line.is_empty() {
            lines += 1;
        }
    }
    if mounts.len() != lines {
        return None;
    }
    // What:     `WrittenTable { mounts }` builds the one value a caller compares, and the tail of a `return`
    //           means it is this function's answer.
    // Why:      The caller compares the mount numbers of its rows with another table's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { mounts };
    // ```
    return Some(WrittenTable {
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
