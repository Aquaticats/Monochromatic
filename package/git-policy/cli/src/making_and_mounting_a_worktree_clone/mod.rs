//! Makes a worktree as a ZFS clone of the checkout,
//! mounts and unmounts the clone's folder,
//! and keeps the slot records,
//! receipts and mount-table reads every step of that route goes through.

pub mod attaching_a_zfs_clone_folder;
pub mod making_a_clone_of_a_worktree_with_zfs;
pub mod reading_the_datasets_zfs_mounts;
pub mod the_account_companion_of_the_zfs_add;
pub mod the_receipts_and_requests_of_a_clone_mount;
pub mod the_record_and_the_lock_the_zfs_clone_route_keeps;
pub mod the_state_of_one_zfs_clone_slot;
pub mod unmounting_a_zfs_clone_folder;
