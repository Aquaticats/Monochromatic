//! Runs the person's own command around real Git,
//! copies the ignored state into the worktree it created,
//! and finishes with the work that outlives it:
//! the snapshot's trash handed to the commit service,
//! the new worktree's packages repaired,
//! and the exit status the person reads.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_copy_after_lock.rs`:
//!   what is left to do once a created worktree holds its ignored state:
//!   its package-manager repair,
//!   and the trash a snapshot left there,
//!   handed to the commit service.
//! - `worktree_copy_creation_settlement.rs`:
//!   what one creating command does around real Git:
//!   the record of the add it makes,
//!   the cheap-worktree ladder and the child Git it starts,
//!   the ignored-state copy into the worktree it created,
//!   and the settlement of a destination Git refused.
//! - `worktree_copy_settles_one_invocation.rs`:
//!   the settlement of one forwarded invocation:
//!   its bypasses,
//!   what a dead owner left to recover,
//!   and the creating command handed to its own settlement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // running_one_command_and_cleaning_up_the_worktree_it_made/index.ts: one `export * from './file'` per module below.
//! ```
/// What is left to do once a created worktree holds its ignored state:
/// its package-manager repair,
/// and the trash a snapshot
///  left there,
/// handed to the commit service.
#[cfg(unix)]
pub mod worktree_copy_after_lock;

/// What one creating command does around real Git:
/// the record of the add it makes,
/// the cheap-worktree ladder and the child Git it starts,
/// the ignored-state copy into the worktree it created,
/// and the settlement of a destination Git refused.
#[cfg(unix)]
pub mod worktree_copy_creation_settlement;

/// The settlement of one forwarded invocation:
/// its bypasses,
/// what a dead owner left to recover,
/// and the creating command handed to its own settlement.
#[cfg(unix)]
pub mod worktree_copy_settles_one_invocation;
