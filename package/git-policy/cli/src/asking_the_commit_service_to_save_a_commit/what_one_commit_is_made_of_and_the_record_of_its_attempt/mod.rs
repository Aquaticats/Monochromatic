//! Holds what one commit is made of and the record of its attempt:
//! the values,
//! shapes and index listing an attempt is built from,
//! the message and identity the commit carries,
//! the commit an amend or a retry of a captured change makes,
//! the small steps of a service commit,
//! and the record of where its time went and why it stopped,
//! a worktree with no route to the service among the reasons.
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
//! - `service_commit_stop_without_a_route.rs`:
//!   the stop a commit gives when its worktree has no route to the commit service.
//! - `service_message_the_identity.rs`:
//!   the identities a commit the service lands records.
//! - `service_amend.rs`:
//!   what an amend takes from the commit it replaces:
//!   parents,
//!   message and author.
//! - `service_amend_replayed_the_commit_made_again.rs`:
//!   the commit an amend makes on the branch as it is now:
//!   where it is written,
//!   how it is signed,
//!   and the request that lands it.
//! - `service_message_what_a_commit_says.rs`:
//!   the message and subject of an existing commit,
//!   read for an amend or a fixup.
//! - `service_message.rs`:
//!   the message and identities of a service commit,
//!   made as native `git commit` makes them.
//! - `service_commit_input_notes_and_embedded_commit.rs`:
//!   the small steps of a service commit and the commit the service builds itself.
//! - `service_prepare_ready_shapes.rs`:
//!   the shapes a service preparation hands back.
//! - `service_replay_the_captured_change.rs`:
//!   what a first preparation captured,
//!   kept for the retry,
//!   and the records a replay speaks in.
//! - `service_amend_replayed.rs`:
//!   the commit an amend makes when the branch moved under it:
//!   the amended commit's own author,
//!   committer,
//!   message and signature,
//!   on the replayed tree,
//!   on top of the branch as it is now.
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

/// The shapes a service preparation hands back.
pub mod service_prepare_ready_shapes;

/// The stop a commit gives when its worktree has no route to the commit service.
pub mod service_commit_stop_without_a_route;

/// The small steps of a service commit and the commit the service builds itself.
pub mod service_commit_input_notes_and_embedded_commit;

/// What a first preparation captured,
/// kept for the retry,
/// and the records a replay speaks in.
pub mod service_replay_the_captured_change;

/// The message and identities of a service commit,
/// made as native `git commit` makes them.
/// The identities a commit the service lands records.
pub mod service_message_the_identity;

/// The message and subject of an existing commit,
/// read for an amend or a fixup.
pub mod service_message_what_a_commit_says;

pub mod service_message;

/// What an amend takes from the commit it replaces:
/// parents,
/// message and author.
pub mod service_amend;

/// The commit an amend makes when the branch moved under it:
/// the amended commit's own author,
/// committer,
/// message and signature,
/// on the replayed tree,
/// on top of the branch as it is now.
/// The commit an amend makes on the branch as it is now,
/// its fields,
/// and the request that lands it.
pub mod service_amend_replayed_the_commit_made_again;

pub mod service_amend_replayed;
