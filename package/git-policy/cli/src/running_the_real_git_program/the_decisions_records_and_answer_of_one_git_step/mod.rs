//! Holds what one Git step is given and what is kept about it:
//! the command it is about to run,
//! the bound it is waited for,
//! whether it may run again or be ended,
//! which step failed and with what status,
//! the words of a long step named without the person's own,
//! how long each step took,
//! and the exit status and bytes a captured Git query gave.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `forwarded_command_without_autocorrection.rs`
//! - `git_step_arguments.rs`:
//!   the arguments of a Git step that ran long,
//!   named in its record with every word the person typed left out.
//! - `the_output_a_captured_query_gives.rs`:
//!   what one captured Git query produced:
//!   its exit status and the exact bytes of each stream.
//! - `transaction_step_durations.rs`:
//!   the Git steps a command ran,
//!   each with its name,
//!   start and duration,
//!   for the timing records.
//! - `git_step_failure.rs`:
//!   the last Git step of this process that failed,
//!   and the status it exited with,
//!   for the timing record.
//! - `which_git_steps_run_again_or_end_early.rs`:
//!   which Git steps may be run again after a refused process and which may be ended at a ceiling.
//! - `how_long_a_git_step_is_waited_for.rs`:
//!   how long a Git step is waited for and what happens at the bound.
//! - `transaction_git_step_about_to_start.rs`:
//!   one Git step of a transaction at the moment before it starts,
//!   the child command and input file it is started from,
//!   and what the wrapper answers once it ended.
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

/// One Git step of a transaction at the moment before it starts,
/// and what the wrapper answers once it ended.
pub mod transaction_git_step_about_to_start;

/// Which Git steps may be run again after a refused process and which may be ended at a ceiling.
pub mod which_git_steps_run_again_or_end_early;

/// How long a Git step is waited for and what happens at the bound.
pub mod how_long_a_git_step_is_waited_for;

/// The Git steps a command ran,
/// each with its name,
/// start and duration,
/// for the timing records.
pub mod transaction_step_durations;

/// The arguments of a Git step that ran long,
/// named in its record with every word the person typed left out.
pub mod git_step_arguments;
