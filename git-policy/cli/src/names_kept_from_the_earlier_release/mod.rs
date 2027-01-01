//! Moves files kept under the old program name to the new name,
//! checks whether the old commit helper still runs by reading one process's command line and retires the units and socket it left,
//! and holds the one provider that asks real Git for a repository fact.

pub mod moving_kept_files_to_the_new_names;
pub mod reading_one_process_command_line_to_find_the_earlier_service;
pub mod talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left;
pub mod telling_whether_an_earlier_commit_service_still_runs;
pub mod the_provider_that_asks_real_git_for_a_repository_fact;
