//! The names this release and the release before it answer to, which of two release numbers is newer, and the adding of an earlier release's log lines into the current log.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `earlier_log_lines_added_to_current_log.rs`:
//!   the lines of a log an earlier release wrote added to the log under the current name,
//!   restartable after a kill.
//! - `earlier_log_lines_journal_held_and_recorded.rs`:
//!   the journal of a log fold:
//!   a round,
//!   a record's text and the journal file held with its lock.
//! - `file_open_for_write_by_any_process.rs`:
//!   whether any process has a file open for writing,
//!   found with a read lease that is taken and given back at once.
//! - `service_release_order.rs`:
//!   which of two release texts of this program is the newer one,
//!   so a client keeps a service at least as new as its own.
//! - `the_lines_of_a_log_compared_and_appended.rs`:
//!   the bytes of a log as a fold of it uses them:
//!   a round's bytes and the older copies they may already be in,
//!   the one write that adds them,
//!   and how a fold of one log ended.
//! - `wrapper_names_old_and_new.rs`:
//!   the names this program answers to and keeps on disk,
//!   each as the current spelling and the one an earlier release used.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // names_this_release_and_the_one_before/index.ts: one `export * from './file'` per module below.
//! ```
/// The names this program answers to and keeps on disk,
///  each as the current spelling and the one an earlier release used.
pub mod wrapper_names_old_and_new;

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

/// Which of two release texts of this program is the newer one.
pub mod service_release_order;
