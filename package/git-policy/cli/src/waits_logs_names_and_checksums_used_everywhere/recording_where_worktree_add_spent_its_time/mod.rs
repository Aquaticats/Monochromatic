//! The record of where one wrapped worktree creation spent its time.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `add_standing_notice_step_words.rs`:
//!   every step an add enters,
//!   and the words a person reads for it.
//! - `add_standing_notice.rs`:
//!   the line a `git worktree add` prints while it is still running,
//!   the thread that prints it,
//!   and the step it is in.
//! - `add_timing_record.rs`:
//!   the accounting of one add's steps and the JSON line written for it.
//! - `add_timing_steps.rs`:
//!   the recording one thread runs for its add,
//!   and the steps it publishes as it enters and leaves them.
//! - `where_worktree_add_spent_its_time.rs`:
//!   the record of where one wrapped `git worktree add` spent its time,
//!   step by step,
//!   appended beside the commit timing record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recording_where_worktree_add_spent_its_time/index.ts: one `export * from './file'` per module below.
//! ```
/// Every step an add enters,
/// and the words a person reads for it.
pub mod add_standing_notice_step_words;

/// The line a `git worktree add` prints while it is still running,
/// naming the step it is in.
pub mod add_standing_notice;

/// The accounting of one add's steps and the JSON line written for it.
pub mod add_timing_record;

/// The recording one thread runs for its add,
/// and the steps it publishes as it enters and leaves them.
pub mod add_timing_steps;

/// The record of where one wrapped `git worktree add` spent its time,
/// step by step,
/// appended beside the commit timing record.
pub mod where_worktree_add_spent_its_time;
