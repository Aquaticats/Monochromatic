//! Hands the person's command to real Git with its own arguments,
//! streams and environment,
//! ends the wrapper as that Git ended with its signals and exit codes,
//! reads the answers of one `git rev-parse` report,
//! holds the command a step hands the top level to run next,
//! and says whether the name of a running process is Git's or one of its helpers.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `a_connection_git_lost_before_data_moved.rs`:
//!   the words of a connection Git lost before any data moved,
//!   the host it named,
//!   and the retries' bounded waits and line.
//! - `a_command_to_run_next.rs`:
//!   the command a step hands the top level to run next:
//!   its arguments and the environment it runs with.
//! - `git_command_name.rs`:
//!   whether a process's command name is Git's,
//!   shared by both lock judgements.
//! - `git_report_answers.rs`:
//!   the answers of one `git rev-parse` report the invocation capture reads.
//! - `starting_git_with_the_callers_arguments.rs`
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_a_git_command_reading_its_answers_and_naming_git_processes/index.ts: one `export * from './file'` per module below.
//! ```
/// The words of a connection Git lost before any data moved,
/// its host,
/// and the retries' waits and line.
pub mod a_connection_git_lost_before_data_moved;

/// The command a step hands the top level to run next:
/// its arguments and the environment it runs with.
pub mod a_command_to_run_next;

/// The answers of one `git rev-parse` report the invocation capture reads.
pub mod git_report_answers;

/// Starting real Git with unchanged arguments,
///  streams and exit status.
pub mod starting_git_with_the_callers_arguments;

/// Whether a process's command name is Git's,
/// shared by both lock judgements.
pub mod git_command_name;
