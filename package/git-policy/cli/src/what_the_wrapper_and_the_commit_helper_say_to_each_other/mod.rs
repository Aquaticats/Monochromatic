//! The messages,
//! log lines and saved still-to-do notes that pass between a command and the background commit helper:
//! the protocol lines and the sentence of each failure,
//! the note of a held commit and the scratch an open batch keeps,
//! the socket paths and unit names of one instance,
//! how a command reaches,
//! starts and ends a helper,
//! how a control ends or holds it,
//! and how a commit's records reach the disk.

pub mod finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing;
pub mod how_a_control_ends_or_holds_the_background_commit_helper;
pub mod log_lines_of_the_commit_service;
pub mod making_a_commits_records_reach_the_disk_in_the_background;
pub mod reaching_the_service_of_a_worktree;
pub mod the_names_states_lease_and_verdicts_of_a_queued_work_item;
pub mod the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps;
pub mod the_protocol_lines_and_the_sentence_of_each_failure;
pub mod the_socket_paths_and_unit_names_of_one_service_instance;
