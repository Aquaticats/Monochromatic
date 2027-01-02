//! Debug and warning lines written on standard error without making the writer wait for the reader,
//! and how many older copies of a log are kept.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `how_many_paths_a_message_names.rs`:
//!   how many paths one message names before it says how many more there are.
//! - `how_many_programs_a_message_names.rs`:
//!   how many programs one message names before it says how many more there are.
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
//! - `debug_and_warning_lines_on_standard_error.rs`:
//!   the door over a diagnostic line's words:
//!   a debug record said only when the verbose switch is on,
//!   and a warning said unless the warning switch is off,
//!   each handed to the thread that writes it.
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
//! - `plain_removal_words.rs`:
//!   one sentence with every record word replaced by plain words,
//!   leaving backticked commands and paths as written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // lines_printed_for_the_person/index.ts: one `export * from './file'` per module below.
//! ```
/// How many paths one message names before it says how many more there are.
pub mod how_many_paths_a_message_names;

/// How many programs one message names before it says how many more there are.
pub(crate) mod how_many_programs_a_message_names;

/// Line-oriented debug and warning diagnostics on standard error:
/// the door that chooses a level and asks for its line to be written.
pub mod debug_and_warning_lines_on_standard_error;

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

/// One stream of a command's notices,
/// written whole line by whole line by two threads through one small lock.
pub mod shared_notice_stream;

/// The numbered generations a log's rotations leave,
/// the bound on their bytes and the pass that removes the oldest.
pub mod log_generations_kept_to_a_bound;

/// The process's own standard error descriptor,
/// written without the lock the standard library's shared handle takes.
pub mod standard_error_descriptor;

/// A stream of a command's notices written by a thread of its own,
/// so a reader that stopped draining never holds the command.
pub mod notice_stream_that_does_not_hold_its_writer;

/// This process's standard error as a stream whose every whole line is handed to the thread that writes it,
/// so the thread that says a line never waits for the reader.
pub mod standard_error_off_the_calling_thread;

/// Whether the stream a command says its words on can carry them to a reader,
/// which the null device cannot,
/// so no record a notice was taken from is lost to it.
pub mod standard_error_a_reader_can_read;

/// One sentence with every record word replaced by plain words.
pub(crate) mod plain_removal_words;

/// The sinks a control reads a notice from.
#[cfg(test)]
pub(crate) mod fixture_notice_sinks;
