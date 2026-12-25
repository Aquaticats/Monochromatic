//! Controls for the ZFS clone decisions:
//! which file is cloned,
//! and where one portion of cloned blocks ends.

use super::{
    ZFS_BLOCK_BYTES,
    ZFS_CLONE_MINIMUM_FILE_BYTES,
    ZFS_CLONE_PORTION_BLOCK_BOUND,
    cloned_blocks_in_file,
    file_is_cloned_on_zfs,
    portion_ends_before_adding,
};

/// What:
///  A file at the measured threshold is filled by its bytes and a larger one is cloned.
/// Why:
///  The threshold exists so a one-block file adds no table entry to the pool's write round.
#[test]
fn a_file_is_cloned_only_above_the_measured_threshold() {
    // Source: ZFS_CLONE_MINIMUM_FILE_BYTES in worktree_copy_zfs_clone_memory_bound.rs, measured on the rented ZFS guest.
    assert!(!file_is_cloned_on_zfs(ZFS_CLONE_MINIMUM_FILE_BYTES));
    assert!(!file_is_cloned_on_zfs(ZFS_CLONE_MINIMUM_FILE_BYTES - 1));
    assert!(!file_is_cloned_on_zfs(0));
    assert!(file_is_cloned_on_zfs(ZFS_CLONE_MINIMUM_FILE_BYTES + 1));
    assert!(file_is_cloned_on_zfs(1024 * 1024 * 1024));
}

/// What:
///  Cloned blocks are counted from bytes in ZFS record-size units,
/// and a file copied by bytes adds none.
/// Why:
///  The bound counts table entries,
///  not files,
///  so one 1 GiB file must count as every block it clones.
#[test]
fn cloned_blocks_are_counted_from_the_file_size() {
    // Source: ZFS_BLOCK_BYTES in worktree_copy_zfs_clone_memory_bound.rs, the checkout's recordsize=32K.
    assert_eq!(cloned_blocks_in_file(ZFS_CLONE_MINIMUM_FILE_BYTES), 0);
    assert_eq!(cloned_blocks_in_file(ZFS_CLONE_MINIMUM_FILE_BYTES + 1), 2);
    assert_eq!(cloned_blocks_in_file(ZFS_CLONE_MINIMUM_FILE_BYTES * 2), 2);
    assert_eq!(
        cloned_blocks_in_file(1024 * 1024 * 1024),
        (1024 * 1024 * 1024) / ZFS_BLOCK_BYTES
    );
}

/// What:
///  A portion ends exactly when adding the next file would pass the bound,
/// and an empty portion never ends.
/// Why:
///  Every portion stays within the measured bound,
///  while a single file larger than the bound still gets a portion of its own rather than an empty flush before it.
#[test]
fn a_portion_ends_when_the_next_file_would_pass_the_bound() {
    // Source: ZFS_CLONE_PORTION_BLOCK_BOUND in worktree_copy_zfs_clone_memory_bound.rs, measured on the rented ZFS guest.
    assert!(!portion_ends_before_adding(
        0,
        ZFS_CLONE_PORTION_BLOCK_BOUND
    ));
    assert!(!portion_ends_before_adding(
        0,
        ZFS_CLONE_PORTION_BLOCK_BOUND + 1
    ));
    assert!(!portion_ends_before_adding(
        ZFS_CLONE_PORTION_BLOCK_BOUND - 1,
        1
    ));
    assert!(portion_ends_before_adding(
        ZFS_CLONE_PORTION_BLOCK_BOUND - 1,
        2
    ));
    assert!(portion_ends_before_adding(ZFS_CLONE_PORTION_BLOCK_BOUND, 1));
    assert!(!portion_ends_before_adding(
        ZFS_CLONE_PORTION_BLOCK_BOUND,
        0
    ));
}
