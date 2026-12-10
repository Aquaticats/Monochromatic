//! Runs the git commit command from the typed line to the words the terminal gets:
//! prepares the commit in this process,
//! asks the resident background service to land it,
//! and says what the service's answer means for a commit held behind a reference lock,
//! an attempt sent back to be prepared again,
//! a branch that moved,
//! and a service that went silent or could not be reached.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_commit_after_a_failure.rs`:
//!   what a commit does when the service answered without landing it:
//!   the words for content a prune removed,
//!   and the aftermath of a service that failed or went silent.
//! - `service_commit_the_answers_of_the_service.rs`:
//!   what one commit does with the answer the service gave:
//!   a landed commit,
//!   a commit held behind a reference lock,
//!   an attempt to prepare again,
//!   and the two ways the service says nothing landed.
//! - `service_commit.rs`:
//!   the commit command's path through the commit service.
//! - `commit_command.rs`:
//!   the `git commit` command:
//!   the transaction,
//!   the settled events,
//!   the post-commit gate and the backup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_the_commit_command_and_saying_what_the_service_answered/index.ts: one `export * from './file'` per module below.
//! ```
/// The `git commit` command:
/// the transaction,
/// the settled events,
/// the post-commit gate and the backup.
pub mod commit_command;

/// What one commit does with the answer the service gave.
pub mod service_commit_the_answers_of_the_service;

/// The commit command's path through the commit service.
pub mod service_commit;

/// What a commit does when the service answered without landing it:
/// the words for content a prune removed,
/// and the aftermath of a service that failed or went silent.
pub mod service_commit_after_a_failure;
