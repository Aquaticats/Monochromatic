//! Runs the git commit command from the typed line to the words the terminal gets: prepares the commit in this process, asks the resident background service to land it, and says what the service's answer means for a commit held behind a reference lock, an attempt sent back to be prepared again, a branch that moved, and a service that went silent or could not be reached.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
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
