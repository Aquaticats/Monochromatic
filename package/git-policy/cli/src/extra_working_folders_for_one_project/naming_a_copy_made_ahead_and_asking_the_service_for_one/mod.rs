//! Names the copies the commit service makes ahead of a worktree add,
//! which of them a source owns,
//! how old each is and which ones an add keeps no longer,
//! and writes the record that asks the service for one,
//! with the enqueue,
//! the wake,
//! and the ceilings and the pause a control may shorten.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_snapshot_ahead_asks.rs`:
//!   the seams through which an add reaches the commit service,
//!   and the records that ask it for a snapshot ahead,
//!   and the references both kinds of record carry.
//! - `worktree_snapshot_ahead_names.rs`:
//!   the names a snapshot made ahead of an add carries,
//!   the pool folder it stands in,
//!   and which entries a source keeps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // naming_a_copy_made_ahead_and_asking_the_service_for_one/index.ts: one `export * from './file'` per module below.
//! ```
/// The seams through which an add reaches the commit service,
/// and the records that ask it for a snapshot ahead,
/// and the references both kinds of record carry.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_ahead_asks;

/// The names a snapshot made ahead of an add carries,
/// the pool folder it stands in,
/// and which entries a source keeps.
#[cfg(target_os = "linux")]
pub mod worktree_snapshot_ahead_names;
