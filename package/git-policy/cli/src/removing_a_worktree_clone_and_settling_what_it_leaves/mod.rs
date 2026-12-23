//! Removes a worktree's ZFS clone:
//! proves the removal safe,
//! destroys the snapshots it verified,
//! finishes or cancels a removal that stopped,
//! takes out a clone the kernel will not release,
//! settles the records it leaves,
//! settles a proof-refused clone whose worktree is gone,
//! destroys the origin snapshot each worktree command finds,
//! spells the numbers a removal plan writes,
//! and runs the root handler's sweep of the standing mounts.

pub mod cancelling_a_zfs_clone_removal;
pub mod destroying_the_origin_snapshot_each_worktree_command_finds;
pub mod finishing_a_zfs_clone_removal;
pub mod proving_a_zfs_clone_may_be_removed;
pub mod reading_and_writing_the_record_of_an_owed_snapshot_cleanup;
pub mod removing_a_clone_the_kernel_will_not_release;
pub mod running_the_root_handler_and_the_sweep_it_begins;
pub mod settling_a_proof_refused_clone_whose_worktree_is_gone;
pub mod settling_the_records_of_a_zfs_clone;
pub mod spelling_the_numbers_and_the_start_time_a_removal_plan_writes;
pub mod taking_snapshots_for_the_zfs_clone_route;
pub mod the_commands_that_cancel_a_clone_removal_and_settle_a_clone_record;
