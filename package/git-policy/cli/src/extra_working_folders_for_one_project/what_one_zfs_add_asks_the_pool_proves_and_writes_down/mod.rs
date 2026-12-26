//! What one ZFS add asks the pool,
//! proves and writes down:
//! the preflight that proves the machine and the source may be cloned,
//! the account's delegation and the source's own refusals,
//! every request to the pool with the answer read back and the two inventories,
//! the stop a standing removal plan gives,
//! the durable record and the facts every step is given and answers with,
//! the steps that write the empty slot and its identity,
//! Git's registration and the checkout snapshot with the frozen capture beside it,
//! and the check of the filled worktree with what one fill reads and hands back.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `add_zfs_pool_answers.rs`:
//!   what the pool answered,
//!   read back and refused:
//!   the identities,
//!   the clone's properties,
//!   the mountpoint's sentence.
//! - `add_zfs.rs`:
//!   the device opened behind the gate,
//!   and the snapshot,
//!   the clone and the mount request it sends.
//! - `add_fill_input_and_result.rs`:
//!   what one fill reads and what a filled clone hands back.
//! - `add_fill_check.rs`:
//!   the check of the filled worktree.
//! - `add_source_the_restore_cannot_prove.rs`:
//!   the source shapes the fill's restore would refuse.
//! - `add_zfs_own_destroy.rs`:
//!   destroying the clone and the origin snapshot an add itself made,
//!   after proving each is the object the record names.
//! - `add_zfs_inventories.rs`:
//!   the origin's and the clone's snapshots and bookmarks.
//! - `add_plan_clone_presence.rs`:
//!   what the pool answers about the clone a standing plan records.
//! - `add_route_steps_facts_and_refusal.rs`:
//!   the facts every step is given and the refusal each stops with.
//! - `add_proof_when_a_clone_was_made.rs`:
//!   the time a clone was made,
//!   and whether change times can still be compared with it.
//! - `add_proof_clone_written_record.rs`:
//!   the record of what a new clone counted as written and when it was made.
//! - `add_route_origin_snapshot_receipts.rs`:
//!   the receipt wait and the installed root half's request check.
//! - `add_route_origin_snapshot_mount.rs`:
//!   the add's request that the root half mount its origin snapshot read-only,
//!   and the request that takes the mount away again.
//! - `add_route_steps_clone.rs`:
//!   the clone step:
//!   make or adopt the clone,
//!   publish its inventory,
//!   and ask for its mount.
//! - `add_route_steps_slot_and_registration.rs`:
//!   the empty slot's identity and Git's registration with the scan that settles one.
//! - `add_route_steps_capture_before_the_snapshot.rs`:
//!   the frozen capture taken from the live checkout before the snapshot.
//! - `add_route_steps_snapshot_and_capture.rs`:
//!   the checkout snapshot and the frozen capture taken from it.
//! - `add_route_origin_snapshot_capture.rs`:
//!   the capture read from the origin snapshot's mount and the fallback to today's order.
//! - `add_grants.rs`:
//!   the account's effective delegation,
//!   refused unless it is the decided one.
//! - `add_plan_stop.rs`:
//!   the stop a standing plan leaves,
//!   with the command that ends it.
//! - `add_preflight.rs`:
//!   what A0 proves before the claim writes anything.
//! - `add_route_run_record.rs`:
//!   the record's generation,
//!   a standing record proved to be this add's,
//!   its first write,
//!   and the slot identity every step relies on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const finished = runAZfsAdd(realGit, args, overlay, facts); // null: the ordinary add
//! ```
/// The check of the filled worktree.
pub mod add_fill_check;

/// What one fill reads and what it hands back.
pub mod add_fill_input_and_result;

/// The account's effective delegation over the route's two datasets.
pub mod add_grants;

/// What the pool answers about the clone a standing removal plan records.
pub mod add_plan_clone_presence;

/// The stop a standing removal plan leaves,
/// with the one command that ends it.
pub mod add_plan_stop;

/// One step per phase.
pub mod add_route_steps_facts_and_refusal;

/// The time a clone was made,
/// and whether change times can still be compared with it.
pub(crate) mod add_proof_when_a_clone_was_made;

/// The record of what a new clone counted as written and when it was made.
pub(crate) mod add_proof_clone_written_record;

/// The receipt wait and the installed root half's request check.
pub(crate) mod add_route_origin_snapshot_receipts;

/// The add's request that the root half mount its origin snapshot read-only.
pub(crate) mod add_route_origin_snapshot_mount;

/// The clone step:
/// make or adopt the clone,
/// publish its inventory,
/// and ask for its mount.
pub mod add_route_steps_clone;

/// The pool's calls.
pub mod add_zfs;

/// Destroying the clone and snapshot an add itself made.
pub(crate) mod add_zfs_own_destroy;

/// The origin's and the clone's snapshots and bookmarks.
pub mod add_zfs_inventories;

/// What the pool answered,
/// read back and refused.
pub mod add_zfs_pool_answers;

pub mod add_route_steps_slot_and_registration;

/// The frozen capture taken from the live checkout before the snapshot.
mod add_route_steps_capture_before_the_snapshot;

pub mod add_route_steps_snapshot_and_capture;

/// The capture read from the origin snapshot's mount and the fallback to today's order.
pub(crate) mod add_route_origin_snapshot_capture;

/// What A0 proves before the claim writes anything.
pub mod add_preflight;

/// The add's durable record.
pub mod add_route_run_record;

/// The source shapes the fill's restore would refuse after the clone is made.
pub mod add_source_the_restore_cannot_prove;

pub use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_fill_input_and_result::{
    FillInput,
    Filled,
};

pub use add_grants::{
    read_the_grants,
    refuse_unless_the_decided_ones,
    refuse_without_the_decided_grants,
};
