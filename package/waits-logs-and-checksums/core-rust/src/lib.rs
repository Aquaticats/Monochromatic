//! What:
//!  The crate root of the waits,
//!  logs,
//!  names and checksums library:
//!  it declares every folder of the shared waits,
//!  log lines,
//!  journal entries,
//!  release names,
//!  times,
//!  byte questions,
//!  checksums,
//!  durable file saving,
//!  lock marker,
//!  protocol values and small records the Git policy program uses.
//! Why:
//!  A crate needs one root,
//!  and the bottom shelf of the program became this package so each other part names it as a dependency.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // src/index.ts
//! export * from './each folder';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Appends the lines of an earlier release's log to the current log and removes the earlier one.
pub mod adding_the_lines_of_an_earlier_log_to_the_current_log;
/// Answers once for the crate which bytes separate records,
/// lines,
/// words and path segments in Git output.
pub mod answering_the_byte_questions_a_scan_of_git_output_asks;
/// Asks `chromapm cache-folders` where the cache folders are and reads its answer.
pub mod asking_chromapm_for_cache_folders;
/// The environment variables added for every real Git child the program starts.
pub mod environment_variables_for_git_children;
/// Every name the program answers to or keeps on disk,
/// as the current spelling and the earlier one.
pub mod every_name_this_program_answers_to_and_keeps_on_disk;
/// The kinds of Git step,
/// the longest waits for them and the push deadline setting.
pub mod how_long_the_program_waits_for_git_steps;
/// Sends a line a command printed once to the journal as one datagram without failing the command.
pub mod keeping_a_line_the_wrapper_printed_in_the_journal;
/// Hides passwords in LFS URLs and words the message for a failed step on a worktree path.
pub mod lines_about_worktrees_and_large_files;
/// Debug and warning lines on standard error that never make the writer wait for the reader,
/// and older log copies kept.
pub mod lines_printed_for_the_person;
/// Finds a transaction's hidden Git folder,
/// builds the request that runs Git inside it,
/// and removes it afterwards.
pub mod naming_a_hidden_git_folder_and_the_requests_that_run_git_inside_it;
/// Opens and writes only a plain file,
/// and keeps a path's bytes exact for Git and for messages.
pub mod opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path;
/// Parses one Git step's subcommand and the words after it,
/// split around `--`.
pub mod parsing_the_words_of_a_git_step;
/// Reads path bytes,
/// journal folder identities and whether an earlier release's socket is listening.
pub mod reading_paths_and_listening_sockets_from_the_machine;
/// Reads pathnames as Git prints them and every `core.hooksPath` value with its scope.
pub mod reading_the_pathnames_git_prints_and_the_hook_paths_it_configures;
/// Writes and removes a small file naming the write the program is stuck in.
pub mod recording_the_write_the_program_is_stuck_in;
/// The record of where one push of the commit service spent its time.
pub mod recording_where_a_push_spent_its_time;
/// The record of where one wrapped worktree creation spent its time.
pub mod recording_where_worktree_add_spent_its_time;
/// Saves a file under a new name first,
/// with private folders and sync,
/// so a crash leaves no half file.
pub mod saving_files_so_a_crash_leaves_no_half_file;
/// Sends log entries to the systemd journal over its native socket.
pub mod sending_log_entries_to_the_system_journal;
/// Computes SHA-1 and SHA-256 of bytes,
/// written out in full.
pub mod sha_1_and_sha_256_of_bytes;
/// Lets a test stop or pause the program at a named step through an environment variable.
pub mod stopping_the_program_at_a_named_step_for_tests;
/// Formats that must equal JavaScript's output:
/// hexadecimal,
/// UTC timestamps and compact JSON records.
pub mod text_time_and_records_written_like_javascript;
/// Keeps the start marker that stops a wrapper starting itself as Git,
/// and caches what a Git executable printed for its version.
pub mod the_chain_of_starts_and_the_cached_git_version;
/// The values both ends of the commit protocol check,
/// and the commands,
/// terms and wording a failure gives a person.
pub mod the_checked_message_values_and_the_commands_a_failure_gives;
/// The one failure type of the ignored-file copy and the names its items and private stage containers carry.
pub mod the_failure_and_the_item_names_of_ignored_file_copies;
/// Writes a path or other bytes into a record field as hexadecimal,
/// and reads one back.
pub mod the_fields_of_a_record_with_a_path_as_hexadecimal_bytes;
/// The arguments that switch Git hooks off,
/// the owner a start runs for,
/// and the request,
/// reply and failure of one start.
pub mod the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run;
/// The identity an unchanged file keeps on disk,
/// read from its metadata.
pub mod the_identity_of_a_file_on_disk;
/// The largest fixed file one lint fix may return to the wrapper,
/// which is also the safe read size for a plain file.
pub mod the_largest_fixed_file_the_wrapper_accepts;
/// Takes a test-only variable from an environment,
/// answering nothing in a build without the feature.
pub mod the_one_read_every_test_only_switch_of_the_program_goes_through;
/// Writes the marker in the index lock naming its holder,
/// keeps marked locks ready,
/// and records processes the wrapper started.
pub mod the_proof_that_says_which_process_holds_a_lock;
/// What one judged reference lock and one clearing pass are recorded as,
/// with the limits and words a person is given.
pub mod the_record_limits_and_printed_words_of_a_judged_lock;
/// The standards-review credential that prints redacted and travels only in the user-only work message.
pub mod the_review_credential_that_hides_its_value;
/// Reads which Git folder a worktree's Git folder belongs to,
/// and keeps a reference name as the bytes Git printed.
pub mod what_a_commondir_file_says_and_a_ref_name_as_git_printed_it;
/// Writes down what a wait for Git's index lock found,
/// and keeps the figures its wait time is split into.
pub mod what_a_wait_for_the_index_lock_found_and_where_its_time_went;
/// Tells which release text is newer,
/// and whether any process has a file open for writing.
pub mod which_release_is_newer_and_whether_a_writer_holds_a_file_open;
/// Which process claimed a queued push,
/// and whether it or its push still runs.
pub mod who_claimed_a_queued_push_and_whether_it_still_runs;
/// The record of which process owns a transaction folder or waiting push record,
/// and the verdict it left.
pub mod who_owns_a_transaction_folder;
/// The closed lists of engine failure causes and the points at which policies run.
pub mod why_the_engine_failed_and_where_a_policy_runs;
