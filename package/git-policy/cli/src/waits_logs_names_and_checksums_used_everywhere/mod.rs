//! How long the program waits for a Git step and where that time went,
//! the log lines and journal entries it writes,
//! the names of this release and of what it keeps on disk,
//! the times,
//! the text and the byte questions other programs read,
//! checksums,
//! a path kept as exact or hexadecimal bytes,
//! saving a file so a crash leaves no half of it,
//! the arguments that switch hooks off,
//! the marker that proves who holds a lock,
//! the words of one Git step,
//! the hidden Git folder a request runs in and the Git folder a worktree shares,
//! one read of a test-only switch,
//! the values both ends of the commit protocol check and the review credential they hide,
//! what a start carries so the wrapper cannot start itself,
//! the folders chromapm names for the environment,
//! and the other small things every other entry may use.

pub mod adding_the_lines_of_an_earlier_log_to_the_current_log;
pub mod answering_the_byte_questions_a_scan_of_git_output_asks;
pub mod asking_chromapm_for_cache_folders;
pub mod environment_variables_for_git_children;
pub mod every_name_this_program_answers_to_and_keeps_on_disk;
pub mod how_long_the_program_waits_for_git_steps;
pub mod keeping_a_line_the_wrapper_printed_in_the_journal;
pub mod lines_about_worktrees_and_large_files;
pub mod lines_printed_for_the_person;
pub mod naming_a_hidden_git_folder_and_the_requests_that_run_git_inside_it;
pub mod opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path;
pub mod parsing_the_words_of_a_git_step;
pub mod reading_paths_and_listening_sockets_from_the_machine;
pub mod reading_the_pathnames_git_prints_and_the_hook_paths_it_configures;
pub mod recording_the_write_the_program_is_stuck_in;
pub mod recording_where_a_push_spent_its_time;
pub mod recording_where_worktree_add_spent_its_time;
pub mod saving_files_so_a_crash_leaves_no_half_file;
pub mod sending_log_entries_to_the_system_journal;
pub mod sha_1_and_sha_256_of_bytes;
pub mod stopping_the_program_at_a_named_step_for_tests;
pub mod text_time_and_records_written_like_javascript;
pub mod the_chain_of_starts_and_the_cached_git_version;
pub mod the_checked_message_values_and_the_commands_a_failure_gives;
pub mod the_failure_and_the_item_names_of_ignored_file_copies;
pub mod the_fields_of_a_record_with_a_path_as_hexadecimal_bytes;
pub mod the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run;
pub mod the_identity_of_a_file_on_disk;
pub mod the_largest_fixed_file_the_wrapper_accepts;
pub mod the_one_read_every_test_only_switch_of_the_program_goes_through;
pub mod the_proof_that_says_which_process_holds_a_lock;
pub mod the_record_limits_and_printed_words_of_a_judged_lock;
pub mod the_review_credential_that_hides_its_value;
pub mod what_a_commondir_file_says_and_a_ref_name_as_git_printed_it;
pub mod what_a_wait_for_the_index_lock_found_and_where_its_time_went;
pub mod which_release_is_newer_and_whether_a_writer_holds_a_file_open;
/// Which process claimed a queued push,
/// and whether it or its push still runs.
pub mod who_claimed_a_queued_push_and_whether_it_still_runs;
pub mod who_owns_a_transaction_folder;
pub mod why_the_engine_failed_and_where_a_policy_runs;
