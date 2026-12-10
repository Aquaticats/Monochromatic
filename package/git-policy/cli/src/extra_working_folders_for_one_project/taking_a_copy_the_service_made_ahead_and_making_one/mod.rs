//! The copies the commit service makes ahead of a worktree add:
//! the job that snapshots one source root in the pool,
//! and the look that proves the newest copy equal to the source's index before an add claims it by one rename or waits for one.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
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
//! // taking_a_copy_the_service_made_ahead_and_making_one/index.ts: one `export * from './file'` per module below.
//! ```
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
