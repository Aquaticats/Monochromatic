//! Asks the background commit helper to save a commit and starts it when nothing answers,
//! with what one commit is made of,
//! the hidden Git folder it is prepared in,
//! and the Git a start runs.

pub mod choosing_which_git_each_start_runs;
pub mod creating_the_hidden_git_folder_one_commit_is_prepared_in;
pub mod sending_a_commit_request_to_the_service_and_starting_it;
pub mod what_one_commit_is_made_of_and_the_record_of_its_attempt;
