//! Holds the folder of the pool the copies made ahead of an add stand in,
//! the answer an add's look for one came to,
//! and the work item and the hand-over that give the copies an add proved stale or keeps no longer to the commit service for deletion.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_snapshot_ahead.rs`:
//!   the snapshots the wrapper makes ahead of an add,
//!   and the add's claim of one instead of a snapshot of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_pool_of_copies_made_ahead_and_handing_the_stale_ones_over/index.ts: one `export * from './file'` per module below.
//! ```
/// The answer one add's look for a snapshot came to,
/// and the hand-over of the copies it proved stale.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_ahead;
