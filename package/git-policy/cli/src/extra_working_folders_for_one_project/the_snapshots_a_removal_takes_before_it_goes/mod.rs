//! The snapshots a worktree removal takes before it goes, kept until the removal finishes or gives up.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_snapshot_ahead_names.rs`:
//!   the names a snapshot made ahead of an add carries,
//!   the pool folder it stands in,
//!   and which entries a source keeps.
//! - `worktree_snapshot_ahead_asks.rs`:
//!   the seams through which an add reaches the commit service,
//!   and the records that ask it for a snapshot ahead.
//! - `worktree_snapshot_ahead.rs`:
//!   the snapshots the wrapper makes ahead of an add,
//!   and the add's claim of one instead of a snapshot of its own.
//! - `worktree_snapshot_ahead_claim_facts.rs`:
//!   the plain facts one add's claim of a snapshot ahead is written from,
//!   none of which reads the pool or the commit service:
//!   whether a name below the pool is a directory,
//!   which object a name leads to now,
//!   what the wait came to,
//!   whether the service gave up the add's request,
//!   and the ceiling in the words a person reads.
//! - `worktree_snapshot_ahead_claim.rs`:
//!   what one add does with the snapshots the service made ahead of it:
//!   the proof,
//!   the claim,
//!   the bounded wait and the sweep.
//! - `worktree_snapshot_ahead_job.rs`:
//!   the commit service's own snapshot of a worktree,
//!   made for the add after the one that asked for it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_snapshots_a_removal_takes_before_it_goes/index.ts: one `export * from './file'` per module below.
//! ```
/// The names a snapshot made ahead of an add carries,
/// the pool folder it stands in,
/// and which entries a source keeps.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_ahead_names;

/// The seams through which an add reaches the commit service,
/// and the records that ask it for a snapshot ahead.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_ahead_asks;

/// The answer one add's look for a snapshot came to,
/// and the hand-over of the copies it proved stale.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_ahead;

/// The plain facts one add's claim of a snapshot ahead is written from,
/// none of which reads the pool or the commit service.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_ahead_claim_facts;

/// What one add does with the snapshots the service made ahead of it:
/// the proof,
/// the claim,
/// the bounded wait and the sweep.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_ahead_claim;

/// The commit service's own snapshot of a worktree,
/// made for the add after the one that asked for it.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_ahead_job;
