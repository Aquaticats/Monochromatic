//! Git keeps commits and settings as files in the hidden `.git` folder;
//! this reads them directly and writes the index file back as Git writes it,
//! which is faster than starting Git,
//! and asks real Git which system settings and attribute files it compiles in.

pub mod asking_the_real_git_which_settings_files_it_reads;
pub mod finding_the_git_folders;
pub mod reading_and_writing_the_index_file_of_git;
pub mod reading_branches_tags_and_markers;
pub mod reading_git_settings_from_files;
pub mod reading_saved_commits_and_files;
pub mod settings_that_decide_how_the_index_is_read;
pub mod what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured;
pub mod writing_the_whole_index_file_as_git_writes_it;
