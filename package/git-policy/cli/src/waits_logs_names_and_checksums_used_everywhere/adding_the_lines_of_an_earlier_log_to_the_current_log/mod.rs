//! Adds every line of a log an earlier release wrote to the log this release writes,
//! then removes the earlier log,
//! so a repository whose history is split across both names has one log again.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `earlier_log_lines_journal_held_and_recorded.rs`:
//!   the journal of a log fold:
//!   a round,
//!   a record's text and the journal file held with its lock.
//! - `the_lines_of_a_log_compared_and_appended.rs`:
//!   the bytes of a log as a fold of it uses them:
//!   a round's bytes and the older copies they may already be in,
//!   the one write that adds them,
//!   and how a fold of one log ended.
//! - `earlier_log_lines_added_to_current_log.rs`:
//!   the lines of a log an earlier release wrote added to the log under the current name,
//!   restartable after a kill.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // adding_the_lines_of_an_earlier_log_to_the_current_log/index.ts: one `export * from './file'` per module below.
//! ```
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
