//! Holds what one Git step is given and what is kept about it: the command it is about to run, the bound it is waited for, whether it may run again or be ended, which step failed and with what status, the words of a long step named without the person's own, how long each step took, and the exit status and bytes a captured Git query gave.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `forwarded_command_without_autocorrection.rs`
//! - `git_step_failure.rs`:
//!   the last Git step of this process that failed,
//!   and the status it exited with,
//!   for the timing record.
//! - `the_output_a_captured_query_gives.rs`:
//!   what one captured Git query produced:
//!   its exit status and the exact bytes of each stream.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_decisions_records_and_answer_of_one_git_step/index.ts: one `export * from './file'` per module below.
//! ```
/// The last Git step of this process that failed,
/// and the status it exited with,
/// for the timing record.
pub mod git_step_failure;

/// The one option the wrapper adds to the word that names no command,
///  in a file of its own so the resolution beside it stays inside the line budget.
pub(crate) mod forwarded_command_without_autocorrection;

/// What one captured Git query produced:
/// its exit status and the exact bytes of each stream.
pub mod the_output_a_captured_query_gives;
