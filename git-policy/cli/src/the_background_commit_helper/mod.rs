//! The background helper itself:
//! lands commits in batches,
//! pushes them and tidies up,
//! settles the batches an earlier helper accepted and retires the units it left,
//! runs one command and the package repair a new worktree hands it,
//! keeps what it holds while it lands and sweeps up after the services of removed worktrees,
//! runs the steps of one ZFS add,
//! settles a proof-refused clone whose worktree is gone,
//! and asks systemd's user manager for the unit it runs in.

pub mod after_commit_work_of_the_service;
pub mod ending_the_service_of_a_worktree_a_removal_took_away;
pub mod landing_commits;
pub mod repairs_the_service_runs_for_a_new_worktree;
pub mod running_one_command_and_cleaning_up_the_worktree_it_made;
pub mod running_the_steps_of_one_zfs_add_one_after_another;
pub mod sending_the_commit_request_and_settling_what_landed;
pub mod settling_a_proof_refused_clone_whose_worktree_is_gone;
pub mod settling_the_batches_an_earlier_service_left_open;
pub mod sweeping_up_after_the_services_of_removed_worktrees;
pub mod talking_to_the_systemd_user_manager;
pub mod the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives;
pub mod the_unit_files_an_earlier_release_left;
pub mod what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends;
