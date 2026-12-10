//! Holds the arguments that switch every hook off for a start of real Git and the file-watching monitor off for the wrapper's own starts,
//! which owner a start runs for,
//! and the request,
//! reply and failure one such start is described with.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `transaction_git_request_and_reply_types.rs`:
//!   the request,
//!   reply and failure types of the Git runner and the text of a command line.
//!
//! - `hooks_off.rs`:
//!   start the real Git with every hook switched off,
//!   and with Git's file-watching monitor switched off for the Git the wrapper starts for its own work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run/index.ts: one `export * from './file'` per module below.
//! ```
/// Every real-Git start of the wrapper carries `core.hooksPath` pointing at a directory that never exists,
/// and the Git it starts for its own work also carries `core.fsmonitor=false`.
pub mod hooks_off;

/// The request,
/// reply and failure types of the Git runner and the text of a command line.
pub mod transaction_git_request_and_reply_types;
