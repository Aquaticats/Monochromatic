//! The extra working folders (worktrees) of one project:
//! making,
//! filling,
//! converting,
//! cleaning and removing them,
//! refusing a move that would rename a clone's slot,
//! the copies the helper makes ahead of an add,
//! the attributes and the state each look is judged by,
//! the locks cleared and the words read before a command reaches one,
//! and the doctor report with the ZFS route section it prints.

pub mod clearing_the_locks_before_a_fetch_or_push_goes_to_git;
pub mod converting_a_linked_worktree;
pub mod copying_ignored_files_around_one_git_command;
pub mod copying_ignored_files_into_a_stage;
pub mod filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there;
pub mod making_a_worktree_quickly;
pub mod naming_a_copy_made_ahead_and_asking_the_service_for_one;
pub mod planning_a_worktree_add_and_what_git_made;
pub mod printing_the_zfs_route_section_from_one_gather_of_facts;
pub mod reading_and_parsing_one_attributes_file;
pub mod reading_attribute_files_and_proving_removal_cleanliness;

/// Reads the records of a copy of ignored files that did not finish.
pub mod reading_an_unfinished_copy_of_ignored_files;
pub mod reading_the_ignored_files_and_stage_containers_standing_in_the_tree;
pub mod reading_the_state_and_link_of_a_worktree_clone;
pub mod reading_the_wrapper_words_out_of_one_invocation;
pub mod refusing_a_worktree_move_that_would_rename_a_clone;
pub mod removing_a_linked_worktree;
pub mod running_the_doctor_command_and_deciding_its_exit_status;
pub mod taking_a_copy_the_service_made_ahead_and_making_one;
pub mod the_pool_of_copies_made_ahead_and_handing_the_stale_ones_over;
pub mod the_trash_a_worktree_removal_sets_aside;
pub mod walking_one_directory_of_a_copy_pass;
pub mod what_one_zfs_add_asks_the_pool_proves_and_writes_down;
