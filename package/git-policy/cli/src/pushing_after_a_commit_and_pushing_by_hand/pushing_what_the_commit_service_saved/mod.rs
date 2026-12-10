//! Pushes a landed commit in the background, retries, and merges when someone else pushed first.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `held_push_commit_on_the_remote.rs`:
//!   whether Git's own record of a branch's remote says a held push's commit has reached it.
//! - `service_handoff_push_notices.rs`:
//!   what a command says about the pushes this worktree holds and the pushes it queued.
//! - `push_record_of_a_moved_branch.rs`:
//!   the push record a command that moves a branch leaves,
//!   and the hand-off that wakes the service to run it with that command's programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pushing_what_the_commit_service_saved/index.ts: one `export * from './file'` per module below.
//! ```
/// The push record a command that moves a branch leaves,
/// and the hand-off that wakes the service to run it with that command's programs.
pub mod push_record_of_a_moved_branch;

/// What a command says about the pushes this worktree holds and the pushes it queued.
pub mod service_handoff_push_notices;

/// Whether Git's own record of a branch's remote says a held push's commit has reached it.
pub mod held_push_commit_on_the_remote;
