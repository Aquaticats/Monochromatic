//! This wrapper only pretends to be git;
//! this finds the real one,
//! starts it,
//! and answers some questions without starting it:
//! which Git a typed line names,
//! the words of one step and the settings read once,
//! the questions asked of a repository and the layout built from an answer Git gave,
//! whether a worktree is clean enough to copy,
//! a marker's absence decided from the ref files,
//! a merge's values,
//! a push run and stopped when it stalls,
//! what a finished command hands back,
//! and the plans a worktree command carries.

pub mod answering_questions_without_starting_git;
pub mod asking_git_which_worktree_is_the_main_checkout;
pub mod building_the_layout_from_the_places_git_answered;
pub mod clearing_leftover_reference_locks;
pub mod deciding_whether_one_path_entry_is_the_real_git;
pub mod deciding_whether_one_worktree_is_clean_enough_to_copy_from;
pub mod deciding_without_git_whether_a_marker_name_may_exist;
pub mod reading_every_git_setting_once_and_looking_them_up;
pub mod reading_one_git_setting_the_way_git_reads_it;
pub mod running_a_git_command_reading_its_answers_and_naming_git_processes;
pub mod running_a_push_and_stopping_it_when_it_stalls;
pub mod the_decisions_records_and_answer_of_one_git_step;
pub mod the_git_repository_and_worktree_one_command_works_on;
pub mod the_merge_command_line_its_values_and_the_record_of_a_persons_work;
pub mod the_repository_locations_and_worktree_command_plans_of_one_command;
pub mod the_word_a_typed_line_names_and_running_git_for_it;
pub mod what_a_finished_command_hands_back_and_what_a_forward_carries;
pub mod what_clean_deletes_and_which_config_file_is_read_or_written;
pub mod what_one_ignored_file_copy_is_handed_and_answers;
