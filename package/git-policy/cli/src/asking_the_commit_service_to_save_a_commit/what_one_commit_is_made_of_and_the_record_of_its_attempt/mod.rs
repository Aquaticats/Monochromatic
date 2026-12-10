//! Holds what one commit is made of and the record of its attempt: the values, shapes and index listing an attempt is built from, the message and identity the commit carries, the commit an amend or a retry of a captured change makes, the small steps of a service commit, and the record of where its time went and why it stopped, a worktree with no route to the service among the reasons.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `commit_transaction.rs`:
//!   the commit transaction in the incumbent's order,
//!   up to the settled policies.
//! - `commit_index_listings.rs`:
//!   what the private index says:
//!   the intended tree written from it,
//!   the paths with unmerged stages,
//!   and the paths it changes against the recorded base,
//!   each read of it asking at its own start whether that copy is still there.
//! - `commit_stop_reason.rs`:
//!   why one commit did not land,
//!   as the timing record states it.
//! - `commit_timing.rs`:
//!   the record of where one wrapped commit spent its time:
//!   its fields and the clocks that fill them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_one_commit_is_made_of_and_the_record_of_its_attempt/index.ts: one `export * from './file'` per module below.
//! ```
/// The commit transaction in the incumbent's order,
/// up to the settled policies.
pub mod commit_transaction;

/// The record of where one wrapped commit spent its time:
/// its fields and the clocks that fill them.
pub mod commit_timing;

/// Why one commit did not land,
/// as the timing record states it.
pub mod commit_stop_reason;

/// What the private index says:
/// the intended tree written from it,
/// the paths with unmerged stages,
/// and the paths it changes against the recorded base.
pub mod commit_index_listings;
