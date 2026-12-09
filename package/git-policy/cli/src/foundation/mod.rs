//! What:
//!  Small shared building blocks:
//!  private files,
//!  scratch locations,
//!  JSON,
//!  time,
//!  random ids,
//!  paths and bounded parallelism.
//! Why:
//!  Subsystems depend on these and they depend on no subsystem.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_bytes_that_separate_lines_paths_and_words.rs`:
//!   the questions a scan of text asks of one byte,
//!   each answered once for the whole crate:
//!   the NUL that ends a record of a `-z` listing,
//!   the line feed that ends a line,
//!   the space that separates two words,
//!   the slash that separates two parts of a path,
//!   and the four bytes Git's own word splitting calls whitespace.
//! - `current_step_record.rs`:
//!   the record a run keeps of the write it is inside when that write is never ended,
//!   the detail that says what the write does,
//!   and the step file that tells waiting clients what the service is stuck in.
//! - `a_finished_command.rs`:
//!   what a command hands back when it runs:
//!   the status and the streams of one that only finishes,
//!   how a forwarded run ended,
//!   the facts a forward that stays alive around Git carries,
//!   and how it ended.
//! - `a_command_to_run_next.rs`:
//!   the command a step hands the top level to run next:
//!   its arguments and the environment it runs with.
//! - `the_holders_a_forced_removal_hands_over.rs`:
//!   the seam a removal carrying two forces hands the holders its own scan saw over through:
//!   one holder as the scan named it,
//!   the question one scan asks,
//!   what the arm did,
//!   and the refusal a person reads.
//! - `an_engine_failure_exit_code.rs`:
//!   the status a usage,
//!   configuration or wrapper failure ends with.
//! - `shown_so_it_cannot_rewrite_the_line.rs`:
//!   a name another program chose,
//!   shown so that no byte of it can move a terminal's cursor,
//!   end the line or speak as this program.
//! - `file_only_root_may_write.rs`:
//!   reading a file only the account this program runs as may write.
//!   Linux only,
//!   like the handler whose configuration it reads:
//!   the flags and the owner check are the Linux kernel's own.
//! - `file_open_for_write_by_any_process.rs`:
//!   whether any process has a file open for writing,
//!   found with a read lease that is taken and given back at once.
//! - `handler_configuration_keys.rs`:
//!   the keys the root-owned handler configuration holds,
//!   which the wrapper and the root modes both read.
//! - `hexadecimal_of_bytes.rs`:
//!   bytes as lowercase hexadecimal digits,
//!   the one encoder every record,
//!   claim name and audit line spells bytes with.
//! - `iso_time.rs`:
//!   UTC timestamps in the exact form of JavaScript's `toISOString`.
//! - `json_record.rs`:
//!   compact JSON records read and written with the incumbent's `JSON` semantics.
//! - `js_text.rs`:
//!   text operations with the exact semantics of JavaScript's built-ins.
//! - `jsonc_member_text.rs`:
//!   one text value inside one object of a JSONC document.
//! - `lexical_path.rs`:
//!   lexical path normalization.
//! - `name_held_while_one_thread_publishes_it.rs`:
//!   the in-memory claim on a file name that one thread of this process is publishing by the checked rename.
//! - `path_bytes_in_records.rs`:
//!   a path kept as text in a record,
//!   with its bytes in hexadecimal beside the plain text.
//! - `plain_file.rs`:
//!   reading a file only when it is a plain one:
//!   never waiting for a writer,
//!   never following a link,
//!   never past a limit.
//! - `common_directory_of_a_git_directory.rs`:
//!   the common Git directory a worktree's own Git directory belongs to,
//!   read from its `commondir` file.
//! - `git_directory_of_a_pointer_file.rs`:
//!   the Git directory a worktree's `.git` pointer file names,
//!   read by Git's own rule for that file.
//! - `publishing_entries_in_one_open_folder.rs`:
//!   entries created,
//!   filled and published by name below one open folder.
//! - `random_id.rs`:
//!   random identifiers in the layout of the incumbent's `randomUUID`.
//! - `ref_name.rs`:
//!   a reference name as the bytes Git printed,
//!   with the spelling each reader of it takes.
//! - `a_path_inside_a_printed_command.rs`:
//!   a path as the one word a shell reads back,
//!   for a command this program prints for a person to paste.
//! - `the_queue_and_its_thread.rs`:
//!   the queue a line waits in and the thread that writes it:
//!   the value both ends of one queue share,
//!   the policy that says how one queue differs from the other,
//!   the thread that takes lines and writes them,
//!   and the state a control reads.
//! - `the_line_a_refused_thread_writes_where_it_is_said.rs`:
//!   the line a process whose process limit refused the queue's thread writes on the thread that says it,
//!   as much of it as the stream takes at once and never in a wait for a reader.
//! - `lines_written_by_a_thread.rs`:
//!   a caller's side of a queue of lines a thread writes:
//!   the answer a handed line gets,
//!   the hand-over,
//!   the wait for that line to reach the stream,
//!   and the wait the end of a process makes for the lines it handed over.
//! - `the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote.rs`:
//!   the words one diagnostic line is made of:
//!   the two switches a level answers to,
//!   the line an incumbent's tagged logger prints,
//!   the sentence the diagnostics' queue says when its reader stops taking lines,
//!   and the record of the lines this thread wrote.
//! - `shared_notice_stream.rs`:
//!   one stream of a command's notices,
//!   written whole line by whole line by two threads through one small lock.
//! - `standard_error_descriptor.rs`:
//!   the process's own standard error descriptor,
//!   written without the lock the standard library's shared handle takes.
//! - `diagnostic_lines_off_the_calling_thread.rs`:
//!   the diagnostic lines themselves,
//!   written by a thread of their own,
//!   so a reader that stopped draining never holds the command that said them,
//!   and the notice this queue says once when its reader stopped taking lines.
//! - `diagnostic_log.rs`:
//!   the door over a diagnostic line's words:
//!   a debug record said only when the verbose switch is on,
//!   and a warning said unless the warning switch is off,
//!   each handed to the thread that writes it.
//! - `earlier_push_programs_record.rs`:
//!   the record an unreleased branch wrote of a shell's programs,
//!   and the staging files of its writes,
//!   removed by the first command that meets them.
//! - `log_generations_kept_to_a_bound.rs`:
//!   the numbered generations a log's rotations leave,
//!   the bound on their bytes and the pass that removes the oldest.
//! - `notice_stream_that_does_not_hold_its_writer.rs`:
//!   a stream of a command's notices written by a thread of its own,
//!   so a reader that stopped draining never holds the command.
//! - `standard_error_off_the_calling_thread.rs`:
//!   this process's standard error as a stream whose every whole line is handed to the thread that writes it,
//!   so the thread that says a line never waits for the reader.
//! - `standard_error_a_reader_can_read.rs`:
//!   whether the stream a command says its words on can carry them to a reader at all,
//!   which the null device cannot,
//!   so a record a notice was taken from is not lost to a command whose words go nowhere.
//! - `start_directory.rs`:
//!   the directory a command was started in,
//!   read from the process once where the command begins and handed to the code that needs it.
//! - `test_only_switches.rs`:
//!   the one read of every test-only switch,
//!   which a build the release ships holds not at all.
//! - `session_runtime_directory_and_bus_address.rs`:
//!   the one place this crate reads this session's runtime directory and its session-bus address,
//!   which a build made for tests takes from what a control handed in and never from the environment
//!   the test process inherited.
//! - `unix_socket_connect_within_a_deadline.rs`:
//!   a connection to a unix socket that is made within one deadline,
//!   so a socket whose program stopped costs its caller a bounded wait.
//! - `a_record_or_folder_the_account_alone_may_read_and_write.rs`:
//!   the permission bits that keep a file or a folder to the account that made it,
//!   the folders the wrapper creates with them,
//!   and the removal of a folder tree it retires.
//! - `a_record_made_durable_with_a_sync.rs`:
//!   making a record that was already written survive a power loss:
//!   the flush of its file,
//!   the sync of the folder whose entry names it,
//!   and the switch a control makes both no-ops with.
//! - `a_record_read_with_the_reason_it_was_refused.rs`:
//!   reading a record as a regular file,
//!   never through a final link and never past the caller's limit,
//!   and the reason a refusal gives.
//! - `private_storage.rs`:
//!   writing a record whole:
//!   the staging file beside it,
//!   the exclusive publish,
//!   the rename that never replaces a name,
//!   and the names the other three files' callers reach.
//! - `private_storage_replacing_a_record.rs`:
//!   publishing a record over the one the same name already holds,
//!   in one rename,
//!   with or without making it durable.
//! - `a_line_a_command_printed_once_kept_in_the_journal.rs`:
//!   one printed line sent as one journal entry,
//!   with the facts its caller states,
//! - `earlier_log_lines_journal_held_and_recorded.rs`:
//!   the journal of a log fold:
//!   a round,
//!   a record's text and the journal file held with its lock.
//! - `entries_of_one_open_folder.rs`:
//!   one folder held open,
//!   and the entries below it read and listed by name.
//! - `log_lines_appended_without_a_lock.rs`:
//!   one line or entry appended to a log with one write,
//!   and the rotation that takes a full file off its name.
//! - `rename_that_never_replaces.rs`:
//!   the rename that never replaces an existing name,
//!   and the test for a filesystem that cannot do it.
//! - `scratch_entry_removal.rs`:
//!   how one scratch entry is removed within its ceiling,
//!   and which commit scratch trees a later command takes for abandoned.
//! - `the_lines_of_a_log_compared_and_appended.rs`:
//!   the bytes of a log as a fold of it uses them:
//!   a round's bytes and the older copies they may already be in,
//!   the one write that adds them,
//!   and how a fold of one log ended.
//! - `earlier_log_lines_added_to_current_log.rs`:
//!   the lines of a log an earlier release wrote added to the log under the current name,
//!   restartable after a kill.
//! - `earlier_folder_entries_moved_into_current_folder.rs`:
//!   the entries of a folder an earlier release wrote moved into the folder under the current name.
//! - `earlier_name_moved_to_current_in_place.rs`:
//!   where a kept file or folder is,
//!   moved in place from its earlier name on the first need.
//! - `what_a_fold_is_given_and_what_it_answers.rs`:
//!   the kinds of name a fold works on,
//!   what it reads of the process around it,
//!   and how the fold of one name ended.
//! - `what_a_fold_says_to_a_person.rs`:
//!   the two lines a fold says,
//!   one when it waits for an earlier program to stop and one when it could not finish,
//!   each said once in a process.
//! - `earlier_names_folded_into_current.rs`:
//!   every kept name that exists under both spellings folded into the current one when no earlier program writes it.
//! - `kept_names_in_the_git_directories.rs`:
//!   every kept name in a repository's Git directories settled to its current spelling,
//!   and the finder for a reader that moves nothing.
//! - `a_private_scratch_folder_and_the_stale_entries_a_sweep_removes.rs`:
//!   what any scratch folder of this wrapper must be,
//!   how old an entry must be before a preparation removes it,
//!   the sweep that removes the stale entries of one folder,
//!   and which commit scratch trees a later command removes and what one is named.
//! - `scratch_location.rs`:
//!   where short-lived private files live:
//!   the per-user scratch directory and the repository scratch directory,
//!   never the system temporary directory.
//! - `scratch_location_renewal.rs`:
//!   the renewal of a scratch directory's modification time while the command that keeps it is alive,
//!   and how often that happens.
//! - `wrapper_names_old_and_new.rs`:
//!   the names this program answers to and keeps on disk,
//!   each as the current spelling and the one an earlier release used.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // foundation/index.ts: one `export * from './file'` per module below.
//! ```

/// The questions a scan of text asks of one byte,
///  each answered once for the whole crate,
///  and the control that holds the copies of those answers out.
pub mod the_bytes_that_separate_lines_paths_and_words;

/// The permission bits that keep a file or a folder to the account that made it,
/// the folders the wrapper creates with them,
/// and the removal of a folder tree it retires.
pub mod a_record_or_folder_the_account_alone_may_read_and_write;

/// Making a record that was already written survive a power loss:
/// the flush of its file,
/// the sync of the folder whose entry names it,
/// and the switch a control makes both no-ops with.
pub mod a_record_made_durable_with_a_sync;

/// Reading a record as a regular file,
/// never through a final link and never past the caller's limit,
/// and the reason a refusal gives.
pub mod a_record_read_with_the_reason_it_was_refused;

/// Writing a record whole:
/// the staging file beside it,
/// the exclusive publish,
/// the rename that never replaces a name,
/// and the names the other three files' callers reach.
pub mod private_storage;

/// Publishing a record over the one the same name already holds,
/// in one rename,
/// with or without making it durable.
pub mod private_storage_replacing_a_record;

/// One folder held open,
/// and the entries below it read and listed by name.
pub mod entries_of_one_open_folder;

/// Entries created,
/// filled and published by name below one open folder.
pub mod publishing_entries_in_one_open_folder;

/// How one scratch entry is removed within its ceiling,
/// and which commit scratch trees a later command takes for abandoned.
pub mod scratch_entry_removal;

/// What any scratch folder of this wrapper must be:
/// the check that it is this account's private directory,
/// how old an entry must be before a preparation removes it,
/// and the sweep that removes the stale entries of one folder.
pub mod a_private_scratch_folder_and_the_stale_entries_a_sweep_removes;

/// Where short-lived private files live:
///  the per-user scratch directory and the repository scratch directory,
///  never the system temporary directory.
pub mod scratch_location;

/// The renewal of a scratch directory's modification time while the command that keeps it is alive,
///  which is what keeps a sweep from taking a folder someone still uses.
pub mod scratch_location_renewal;

/// The directory a command was started in,
///  read from the process once where the command begins
///  and handed to the code that needs it.
pub mod start_directory;

/// The common Git directory a worktree's own Git directory belongs to,
/// read from its `commondir` file.
pub mod common_directory_of_a_git_directory;

/// The Git directory a worktree's `.git` pointer file names,
/// read by Git's own rule for that file.
pub mod git_directory_of_a_pointer_file;

/// Compact JSON records read and written with the incumbent's `JSON` semantics.
pub mod json_record;

/// One text value inside one object of a JSONC document.
pub mod jsonc_member_text;

/// The keys the root-owned handler configuration holds,
/// which the wrapper and the root modes both read.
pub mod handler_configuration_keys;

/// Reading a file only the account this program runs as may write.
///
/// Linux only,
/// like the handler whose configuration it reads:
/// the flags and the owner check are the
/// Linux kernel's own.
#[cfg(target_os = "linux")]
pub mod file_only_root_may_write;

/// Random identifiers in the layout of the incumbent's `randomUUID`.
pub mod random_id;

/// Bytes as lowercase hexadecimal digits,
/// the one encoder every record,
/// claim name and audit line spells bytes with.
pub mod hexadecimal_of_bytes;

/// Text operations with the exact semantics of JavaScript's built-ins.
pub mod js_text;

/// Line-oriented debug and warning diagnostics on standard error:
/// the door that chooses a level and asks for its line to be written.
pub mod diagnostic_log;

/// The queue a line waits in and the thread that writes it:
/// the value both ends of one queue share,
/// the policy that says how one queue differs from the other,
/// the thread that takes lines and writes them,
/// and the state a control reads.
pub(crate) mod the_queue_and_its_thread;

/// The line a process whose process limit refused the queue's thread writes on the thread that says it,
/// as much of it as the stream takes at once and never in a wait for a reader.
pub(crate) mod the_line_a_refused_thread_writes_where_it_is_said;

/// A caller's side of a queue of lines a thread writes:
/// the answer a handed line gets,
/// the hand-over,
/// the wait for that line to reach the stream,
/// and the wait the end of a process makes for the lines it handed over.
pub mod lines_written_by_a_thread;

/// The words one diagnostic line is made of:
/// the two switches a level answers to,
/// the line an incumbent's tagged logger prints,
/// the sentence the diagnostics' queue says when its reader stops taking lines,
/// and the record of the lines this thread wrote.
pub mod the_words_of_a_diagnostic_line_and_the_lines_this_thread_wrote;

/// The diagnostic lines themselves,
/// written by a thread of their own,
/// so a reader that stopped draining never holds the command that said them.
pub mod diagnostic_lines_off_the_calling_thread;

/// The record an unreleased branch wrote of a shell's programs,
/// and the staging files of its writes,
/// removed by the first command that meets them.
pub mod earlier_push_programs_record;

/// UTC timestamps in the exact form of JavaScript's `toISOString`.
pub mod iso_time;

/// Lexical path normalization.
pub mod lexical_path;

/// Reading a file only when it is a plain one:
/// never waiting for a writer,
/// never following a link,
/// never past a limit.
pub mod plain_file;

/// A path kept as text in a record,
/// with its bytes in hexadecimal beside the plain text.
pub mod path_bytes_in_records;

/// A reference name as the bytes Git printed,
/// with the spelling each reader of it takes.
pub mod ref_name;

/// A path as the one word a shell reads back,
/// for a command this program prints for a person to paste.
pub mod a_path_inside_a_printed_command;

/// One stream of a command's notices,
/// written whole line by whole line by two threads through one small lock.
pub mod shared_notice_stream;

/// The record a run keeps of the write it is inside when that write is never ended,
/// the detail that says what the write does,
/// and the step file that tells waiting clients what the service is stuck in.
pub mod current_step_record;

/// What a command hands back when it runs:
/// the status and the streams of one that only finishes,
/// how a forwarded run ended,
/// the facts a forward that stays alive around Git carries,
/// and how it ended.
pub mod a_finished_command;

/// The command a step hands the top level to run next:
/// its arguments and the environment it runs with.
pub mod a_command_to_run_next;

/// The seam a forced removal hands the holders its own scan saw over through:
/// one holder as the scan named it,
/// the question one scan asks,
/// what the arm did and the refusal a person reads.
pub mod the_holders_a_forced_removal_hands_over;

/// The status a usage,
/// configuration or wrapper failure ends with.
pub mod an_engine_failure_exit_code;

/// The names this program answers to and keeps on disk,
///  each as the current spelling and the one an earlier release used.
pub mod wrapper_names_old_and_new;

/// The rename that never replaces an existing name,
///  and the test for a filesystem that cannot do it.
pub mod rename_that_never_replaces;

/// Where a kept file or folder is,
///  moved in place from its earlier name on the first need.
pub mod earlier_name_moved_to_current_in_place;

/// What a fold is given and what it answers:
/// the kinds of name it folds,
/// the surroundings it reads,
/// how one name's fold ended,
/// and one Git directory's report.
pub mod what_a_fold_is_given_and_what_it_answers;

/// The two lines a fold says to a person,
/// one when it waits for an earlier program to stop and one when it could not finish.
pub mod what_a_fold_says_to_a_person;

/// Every kept name in a repository's Git directories settled to its current spelling,
///  and the finder for a reader that moves nothing.
pub mod kept_names_in_the_git_directories;

/// One line or entry appended to a log with one write,
/// and the rotation that takes a full file off its name.
pub mod log_lines_appended_without_a_lock;

/// The numbered generations a log's rotations leave,
/// the bound on their bytes and the pass that removes the oldest.
pub mod log_generations_kept_to_a_bound;

/// Whether any process has a file open for writing,
/// found with a read lease that is taken and given back at once.
pub mod file_open_for_write_by_any_process;

/// The journal of a log fold:
/// a round,
/// a record's text and the journal file held with its lock.
pub mod earlier_log_lines_journal_held_and_recorded;

/// The bytes of a log as a fold of it uses them:
/// a round's bytes and the older copies they may already be in,
/// the one write that adds them,
/// and how a fold of one log ended.
pub mod the_lines_of_a_log_compared_and_appended;

/// The lines of a log an earlier release wrote added to the log under the current name,
/// restartable after a kill.
pub mod earlier_log_lines_added_to_current_log;

/// The entries of a folder an earlier release wrote moved into the folder under the current name.
pub mod earlier_folder_entries_moved_into_current_folder;

/// Every kept name that exists under both spellings folded into the current one when no earlier program writes it.
pub mod earlier_names_folded_into_current;

/// The one read of every test-only switch,
/// which a build the release ships holds not at all.
pub mod test_only_switches;

/// The one place this crate reads this session's runtime directory and its session-bus address,
/// which a build made for tests takes from what a control handed in and never from the environment
/// the test process inherited.
pub mod session_runtime_directory_and_bus_address;

/// The in-memory claim on a file name that one thread of this process is publishing by the checked rename.
pub mod name_held_while_one_thread_publishes_it;

/// A name another program chose,
/// shown so that no byte of it can move a terminal's cursor,
/// end the line or speak as this program.
pub mod shown_so_it_cannot_rewrite_the_line;

/// The process's own standard error descriptor,
/// written without the lock the standard library's shared handle takes.
pub mod standard_error_descriptor;

/// A stream of a command's notices written by a thread of its own,
/// so a reader that stopped draining never holds the command.
pub mod notice_stream_that_does_not_hold_its_writer;
/// This process's standard error as a stream whose every whole line is handed to the thread that
/// writes it,
/// so the thread that says a line never waits for the reader.
pub mod standard_error_off_the_calling_thread;

/// Whether the stream a command says its words on can carry them to a reader,
/// which the null device cannot,
/// so no record a notice was taken from is lost to it.
pub mod standard_error_a_reader_can_read;

/// A connection to a unix socket that is made within one deadline,
///  so a socket whose program stopped costs its caller a bounded wait.
pub mod unix_socket_connect_within_a_deadline;

/// One printed line sent as one journal entry,
/// so what a command said once is findable after its terminal is gone.
pub mod a_line_a_command_printed_once_kept_in_the_journal;
