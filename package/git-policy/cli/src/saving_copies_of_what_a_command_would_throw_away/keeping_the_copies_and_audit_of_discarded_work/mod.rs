//! Saves a copy of work that a command would throw away,
//! records what was discarded,
//! keeps the report and the audit lines a person reads,
//! and removes old copies.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `abort_discard_guard.rs`:
//!   the linked-worktree policy's carve-out for the abort and skip forms during an operation.
//! - `autostash_carry.rs`:
//!   the stash and conflict stages Git's apply of an autostash left in the commit's scratch repository,
//!   carried back.
//! - `command_conflict_side.rs`:
//!   the `checkout` and `restore` command lines that take one side of a conflicted file.
//! - `conflict_markers.rs`:
//!   the marker lines a committed file still holds,
//!   and the line about an operation a commit left open.
//! - `conflict_side_guard.rs`:
//!   the linked-worktree policy's reading of a `checkout` or `restore` that would replace a conflicted file,
//!   and the refusal that names only the files holding work a person wrote.
//! - `discard_audit_facts.rs`:
//!   the named facts one audit record carries.
//! - `branch_delete_audit.rs`:
//!   the facts one audit line of a deleted branch carries.
//! - `discard_audit_pins.rs`:
//!   whether one audit generation names a saved copy still on disk,
//!   which keeps it past the bound every log shares.
//! - `discard_audit_record.rs`:
//!   everything one audit record states,
//!   and its line as JSON.
//! - `discard_audit.rs`:
//!   the append-only record of every command form that can discard uncommitted state.
//! - `abort_recheck.rs`:
//!   the second measurement of an abort or a skip,
//!   owed immediately before Git starts.
//! - `discarded_store_records.rs`:
//!   the plain values of the descriptor-based reader of the folder of saved copies.
//! - `discarded_prune_stamps.rs`:
//!   the time stamps in the names of saved-copy directories.
//! - `discarded_prune_plan.rs`:
//!   what a pass removes and why.
//! - `discarded_prune_audit_line.rs`:
//!   the audit line one removed directory leaves.
//! - `discarded_prune_problems.rs`:
//!   what can go wrong in a pass over the folder,
//!   the words that say it and the listing.
//! - `discarded_store_calls_by_descriptor.rs`:
//!   the descriptor-relative system calls that reader makes:
//!   open a name without following a link,
//!   ask what it is,
//!   list a directory,
//!   remove a name.
//! - `discarded_store_directory_walk.rs`:
//!   one directory of the folder held open,
//!   counted and emptied through its own descriptor.
//! - `discarded_store.rs`:
//!   the folder of saved copies opened once without following a link,
//!   with every read and removal addressed through descriptors.
//! - `discarded_prune_listing.rs`:
//!   the folder of saved copies read as it stands:
//!   every directory named like the wrapper's own,
//!   oldest first,
//!   with its size and identity and what could not be read.
//! - `discarded_prune_removal.rs`:
//!   removing one directory a pass chose,
//!   and the audit line that says what went,
//!   with the outcome a pass reports.
//! - `where_discarded_copies_live.rs`:
//!   the name of the folder of saved copies below a repository's common Git directory.
//! - `discarded_prune.rs`:
//!   the bound on the folder of saved copies:
//!   age,
//!   size,
//!   audit and doctor report.
//! - `fresh_saved_directory.rs`:
//!   the fresh private directory one invocation sets aside a file in beside the audit log.
//! - `discarded_report.rs`:
//!   what the folder of saved copies holds,
//!   and the text the doctor prints for it,
//!   read without moving anything.
//! - `worktree_removal_nested_repository.rs`:
//!   the branches a nested repository holds,
//!   named in that same log before a removal that takes the repository deletes their objects.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_the_copies_and_audit_of_discarded_work/index.ts: one `export * from './file'` per module below.
//! ```
/// The facts one audit line of a deleted branch carries.
pub mod branch_delete_audit;

/// The `checkout` and `restore` command lines that take one side of a conflicted file.
pub mod command_conflict_side;

/// The fresh private directory one invocation sets aside a file in beside the audit log.
pub mod fresh_saved_directory;

/// The linked-worktree policy's reading of a `checkout` or `restore` that would replace a conflicted file,
///  and the refusal that names every file it would replace.
pub mod conflict_side_guard;

/// The linked-worktree policy's carve-out for the abort and skip forms during an operation.
pub mod abort_discard_guard;

/// The second measurement of an abort or a skip,
/// owed immediately before Git starts.
pub mod abort_recheck;

/// The append-only record of every command form that can discard uncommitted state.
pub mod discard_audit;

/// The named facts one audit record carries.
pub mod discard_audit_facts;

/// Everything one audit record states,
/// and its line as JSON.
pub mod discard_audit_record;

/// Whether one audit generation names a saved copy still on disk,
/// which keeps it past the bound every log shares.
pub mod discard_audit_pins;

/// The folder of saved copies read as it stands:
/// every directory named like the wrapper's own,
/// oldest first,
/// with its size and identity and what could not be read.
pub mod discarded_prune_listing;

/// Removing one directory a pass chose,
/// and the audit line that says what went.
pub mod discarded_prune_removal;

/// The bound on the folder of saved copies:
/// age,
/// size,
/// audit and doctor report.
pub mod discarded_prune;

/// What the folder of saved copies holds,
/// and the text the doctor prints for it,
/// read without moving anything.
pub mod discarded_report;

/// The audit line one removed directory leaves.
pub mod discarded_prune_audit_line;

/// The folder of saved copies inside a Git directory,
/// and where the copy that is kept is put.
pub mod where_discarded_copies_live;

/// What a pass removes and why.
pub mod discarded_prune_plan;

/// What can go wrong in a pass over the folder,
/// the words that say it and the listing.
pub mod discarded_prune_problems;

/// The time stamps in the names of saved-copy directories.
pub mod discarded_prune_stamps;

/// The folder of saved copies opened once without following a link,
/// with every read and removal addressed through descriptors.
pub mod discarded_store;

/// The plain values of the descriptor-based reader of the folder of saved copies.
pub mod discarded_store_records;

/// The descriptor-relative system calls the folder of saved copies is read and removed through.
#[cfg(unix)]
pub mod discarded_store_calls_by_descriptor;

/// One directory of the folder of saved copies held open,
/// counted and emptied through its own descriptor.
#[cfg(unix)]
pub mod discarded_store_directory_walk;

/// The marker lines a committed file still holds,
/// and the line about an operation a commit left open.
pub mod conflict_markers;

/// The stash and conflict stages Git's apply of an autostash left in the commit's scratch repository,
/// carried back.
pub mod autostash_carry;

/// The branches a nested repository holds,
/// named in that same log before a removal that takes the repository deletes their objects.
pub mod worktree_removal_nested_repository;
