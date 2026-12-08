//! Starts real Git with hooks off or with the caller's arguments, and describes a run and its answer.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_command_to_run_next.rs`:
//!   the command a step hands the top level to run next:
//!   its arguments and the environment it runs with.
//! - `a_finished_command.rs`:
//!   what a command that only finishes hands back:
//!   the exit status and the bytes of each stream.
//! - `what_a_git_run_asks_and_answers.rs`:
//!   the request,
//!   reply and failure types of the Git runner and the text of a command line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // starting_git_and_describing_a_run/index.ts: one `export * from './file'` per module below.
//! ```
/// What a command that only finishes hands back:
/// the exit status and the bytes of each stream.
pub mod a_finished_command;

/// The command a step hands the top level to run next:
/// its arguments and the environment it runs with.
pub mod a_command_to_run_next;

/// The request,
/// reply and failure types of the Git runner and the text of a command line.
pub mod what_a_git_run_asks_and_answers;
