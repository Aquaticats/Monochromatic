//! Pushes a landed commit in the background, retries, and merges when someone else pushed first.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `held_push_commit_on_the_remote.rs`:
//!   whether Git's own record of a branch's remote says a held push's commit has reached it.
//! - `held_push_holder_and_verdict.rs`:
//!   which command will decide a held commit's post-commit checks,
//!   and the verdict that command left.
//! - `push_record_of_a_moved_branch.rs`:
//!   the push record a command that moves a branch leaves,
//!   and the hand-off that wakes the service to run it with that command's programs.
//! - `push_record_waiting_for_its_programs.rs`:
//!   the field a push record of a moved branch carries while the programs its push must run with are still on their way,
//!   the rule that keeps a round from claiming such a record before they arrive,
//!   and the sentence a command says about one.
//! - `service_handoff_push_notices.rs`:
//!   what a command says about the pushes this worktree holds and the pushes it queued.
//! - `service_journal_restored_at_start.rs`:
//!   the plan of the pushes waiting for a new try and the repositories an earlier service was woken for,
//!   read at a service's start on a thread of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pushing_what_the_commit_service_saved/index.ts: one `export * from './file'` per module below.
//! ```
/// The field a push record of a moved branch carries while the programs its push must run with are still on their way,
/// the rule that keeps a round from claiming such a record before they arrive,
/// and the sentence a command says about one.
pub mod push_record_waiting_for_its_programs;

/// The push record a command that moves a branch leaves,
/// and the hand-off that wakes the service to run it with that command's programs.
pub mod push_record_of_a_moved_branch;

/// What a command says about the pushes this worktree holds and the pushes it queued.
pub mod service_handoff_push_notices;

/// Whether Git's own record of a branch's remote says a held push's commit has reached it.
pub mod held_push_commit_on_the_remote;

/// Which command will decide a held commit's post-commit checks,
/// and the verdict that command left.
pub mod held_push_holder_and_verdict;

/// The plan of the pushes waiting for a new try and the repositories an earlier service was woken for,
/// read at a service's start on a thread of its own.
pub mod service_journal_restored_at_start;
