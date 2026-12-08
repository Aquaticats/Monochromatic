//! The lines that say where time went in a commit and which Git runs the service started.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_durable_syncs.rs`:
//!   the syncs one landing made,
//!   what each was for and how long it took,
//!   and the words its answer gives for them.
//! - `service_journal_folder_of_an_instance.rs`:
//!   the journal folder the unit gives an instance,
//!   and the state folder that holds it.
//! - `service_journal_record_age.rs`:
//!   how old a finished batch's record is,
//!   read from the clocks the record itself carries.
//! - `service_log_lines_off_the_calling_thread.rs`:
//!   the service's log lines on standard error,
//!   written by a thread of their own so no landing waits for the stream.
//! - `service_step_instants.rs`:
//!   the instants at which the named steps of one request were reached,
//!   which a control reads for the scopes of its own fixture.
//! - `service_step_instants_kept_while_the_process_runs.rs`
//! - `service_timing.rs`:
//!   the lines the commit service writes about its life and about the time each request took,
//!   and the parts they are made of re-exported from here.
//! - `service_timing_answered_line.rs`:
//!   the one line each answered request gets.
//! - `service_timing_capture_test_support.rs`: Test-only capture of the service's log entries: a control runs code and gets the entries it wrote.
//! - `service_timing_life_lines.rs`:
//!   the lines about the service's own life.
//! - `service_timing_line_text.rs`:
//!   the prefix of every line,
//!   the wall clock it states,
//!   and the text of one line.
//! - `service_timing_log_entry.rs`:
//!   writing one entry,
//!   and the three macros every call site uses.
//! - `inner_git_words.rs`:
//!   where the words of a Git run the wrapper or the service started on its own go,
//!   now that none carries `--quiet`.
//! - `service_timing_records.rs`:
//!   what one request's timing is made of.
//! - `service_timing_wait_line.rs`:
//!   the line about the wait for the index lock,
//!   and the read of a step's duration from a line already written.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // log_lines_of_the_commit_service/index.ts: one `export * from './file'` per module below.
//! ```
/// The syncs one landing made,
/// what each was for and how long it took,
/// and the words its answer gives for them.
pub mod service_durable_syncs;

/// Where the words of a Git run the wrapper or the service started on its own go,
/// now that none carries `--quiet`.
pub mod inner_git_words;

/// How old a finished batch's record is,
/// read from the clocks the record itself carries.
pub mod service_journal_record_age;

/// The instants at which the named steps of one request were reached,
/// which a control reads for the scopes of its own fixture.
pub(crate) mod service_step_instants;

/// The service's log lines on standard error,
/// written by a thread of their own so no landing waits for the stream.
pub mod service_log_lines_off_the_calling_thread;

/// What one request's timing is made of.
pub mod service_timing_records;

/// The line about the wait for the index lock,
/// and the read of a step's duration from a line already written.
pub mod service_timing_wait_line;

/// The one line each answered request gets.
pub mod service_timing_answered_line;

/// The prefix of every line,
/// the wall clock it states,
/// and the text of one line.
pub mod service_timing_line_text;

/// The lines about the service's own life.
pub mod service_timing_life_lines;

/// Writing one entry,
/// the sink it goes to,
/// and the three macros every call site uses.
pub mod service_timing_log_entry;

/// The lines the commit service writes about its life and about the time each request took,
/// and the parts they are made of re-exported from here.
pub mod service_timing;

/// The journal folder the unit gives an instance,
/// and the state folder that holds it.
pub mod service_journal_folder_of_an_instance;
