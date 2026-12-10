//! Reads the command line of one process and says whether that process is the commit service of a worktree,
//! with the words that start the service mode,
//! the journal and instance options each release passed,
//! and the answers the look gives when it finds one or cannot look at all.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `earlier_service_process_look_answers.rs`:
//!   what the look at an earlier commit service answers with,
//!   and the words of a service's start it reads.
//! - `earlier_service_process_start_arguments.rs`:
//!   which earlier commit service one command line of a process names.
//! - `earlier_service_process_look.rs`:
//!   the look at the running processes and the sockets that tells whether a commit service of an earlier release may
//!   still run or may start for a worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_one_process_command_line_to_find_the_earlier_service/index.ts: one `export * from './file'` per module below.
//! ```
/// What the look at an earlier commit service answers with,
/// and the words of a service's start it reads.
pub mod earlier_service_process_look_answers;

/// Which earlier commit service one command line of a process names.
pub mod earlier_service_process_start_arguments;

/// The look at the running processes and the sockets that tells whether a commit service of an earlier release may
/// still run or may start for a worktree.
pub mod earlier_service_process_look;
