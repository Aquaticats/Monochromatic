//! Runs real Git for a commit, with its limits and the rules for running a step again.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `git_step_arguments.rs`:
//!   the arguments of a Git step that ran long,
//!   named in its record with every word the person typed left out.
//! - `transaction_git_step_words.rs`:
//!   the subcommand of a Git step,
//!   the words after it,
//!   and their split into options,
//!   names and paths.
//! - `which_git_steps_run_again_or_end_early.rs`:
//!   which Git steps may be run again after a refused process and which may be ended at a ceiling.
//! - `transaction_step_durations.rs`:
//!   the Git steps a command ran,
//!   each with its name,
//!   start and duration,
//!   for the timing records.
//! - `how_long_a_git_step_is_waited_for.rs`:
//!   how long a Git step is waited for and what happens at the bound.
//! - `transaction_git_step_about_to_start.rs`:
//!   one Git step of a transaction at the moment before it starts,
//!   the child command and input file it is started from,
//!   and what the wrapper answers once it ended.
//! - `running_git_for_a_transaction.rs`:
//!   running real Git for transaction,
//!   recovery and landing work.
//! - `transaction_git_awaiting.rs`:
//!   running real Git for a caller that is itself a task of the runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_git_for_a_transaction/index.ts: one `export * from './file'` per module below.
//! ```
/// Running real Git for transaction,
///  recovery and landing work.
pub mod running_git_for_a_transaction;

/// Running real Git for a caller that is itself a task of the runtime.
pub mod transaction_git_awaiting;

/// One Git step of a transaction at the moment before it starts,
/// and what the wrapper answers once it ended.
pub mod transaction_git_step_about_to_start;

/// The subcommand of a Git step,
/// the words after it,
/// and their split into options,
/// names and paths.
pub mod transaction_git_step_words;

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
