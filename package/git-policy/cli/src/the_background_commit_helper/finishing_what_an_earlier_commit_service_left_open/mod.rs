//! Finishes, when a person asks, the commits an earlier release's background commit program accepted and did not save, once a look at the machine's processes and folders finds none of that program still running.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `earlier_service_look_paths.rs`:
//!   the questions about the file system that the look at an earlier commit service asks:
//!   the bytes that spell a path,
//!   the part of a path the file system knows,
//!   and the identity of each earlier journal that exists.
//! - `earlier_service_process_look_answers.rs`:
//!   what the look at an earlier commit service answers with,
//!   and the words of a service's start it reads.
//! - `earlier_service_process_start_arguments.rs`:
//!   which earlier commit service one command line of a process names.
//! - `earlier_unix_sockets_that_listen.rs`:
//!   whether a socket of an earlier release's unit listens,
//!   read from the table of unix sockets.
//! - `earlier_service_process_look.rs`:
//!   the look at the running processes and the sockets that tells whether a commit service of an earlier release may
//!   still run or may start for a worktree.
//! - `service_server_land_group_the_batches_left_open.rs`:
//!   the batches an earlier service left open,
//!   settled before this one lands.
//! - `earlier_service_journal_adopted.rs`:
//!   the batches the commit service of an earlier release left open,
//!   finished by the service of this release when none runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // finishing_what_an_earlier_commit_service_left_open/index.ts: one `export * from './file'` per module below.
//! ```
/// The batches the commit service of an earlier release left open,
/// finished by the service of this release when none runs.
pub mod earlier_service_journal_adopted;

/// The questions about the file system that the look at an earlier commit service asks:
/// the bytes that spell a path,
/// the part of a path the file system knows,
/// and the identity of each earlier journal that exists.
pub mod earlier_service_look_paths;

/// What the look at an earlier commit service answers with,
/// and the words of a service's start it reads.
pub mod earlier_service_process_look_answers;

/// Which earlier commit service one command line of a process names.
pub mod earlier_service_process_start_arguments;

/// The look at the running processes and the sockets that tells whether a commit service of an earlier release may
/// still run or may start for a worktree.
pub mod earlier_service_process_look;

/// Whether a socket of an earlier release's unit listens,
/// read from the table of unix sockets.
pub mod earlier_unix_sockets_that_listen;

/// Lands one group of queued requests as a batch and answers each client.
/// The batches an earlier service left open,
/// settled before this one lands.
pub mod service_server_land_group_the_batches_left_open;
