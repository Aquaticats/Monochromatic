//! Lands a batch of prepared commits on a branch and updates the index without starting Git.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `index_reset_path_names.rs`:
//!   in-process index update:
//!   the names Git refuses under its protection settings,
//!   which the reset leaves to Git.
//! - `index_reset_publish.rs`:
//!   in-process index update:
//!   the lock proof,
//!   the temporary file and the file mode of the landing's private index.
//! - `index_reset_tree.rs`:
//!   in-process index update:
//!   the trees a path-limited reset reads.
//! - `index_reset_worktree_stat_source.rs`:
//!   in-process index update:
//!   the choice of where a new entry's stat data comes from,
//!   and the trait a proof implements.
//! - `index_reset_worktree_stat_request.rs`:
//!   in-process index update:
//!   the bounds,
//!   the seams a control changes the file at and what one path asks.
//! - `index_reset_worktree_stat_proofs.rs`:
//!   in-process index update:
//!   the proofs that a file holds the commit's bytes and did not move while it
//!   was read.
//! - `index_reset_worktree_stat_landing.rs`:
//!   in-process index update:
//!   the worktree a landing holds open and proves every path against.
//! - `index_reset_worktree_stat.rs`:
//!   in-process index update:
//!   the worktree's stat data for a path the reset writes,
//!   recorded only where the file provably holds the commit's bytes:
//!   the two entry functions that prove one path.
//! - `index_reset_selection.rs`:
//!   in-process index update:
//!   the index entries a landing's change list takes,
//!   selected in one pass over the entries and the names.
//! - `index_reset.rs`:
//!   in-process index update:
//!   a path-limited mixed reset of an index held in memory.
//! - `index_reset_file_names_and_checksums.rs`:
//!   in-process index update:
//!   the bounds,
//!   the checksums and the names the landing's update reads.
//! - `index_reset_file_surroundings.rs`:
//!   in-process index update:
//!   the layout,
//!   the settings and the objects the update reads around the index file.
//! - `index_reset_file_reading.rs`:
//!   in-process index update:
//!   the index file read,
//!   and the attribute directories its entries name.
//! - `index_reset_worktree_stat_carried.rs`:
//!   in-process index update:
//!   the stat data the index the commit was staged through already recorded for a path whose file it can vouch
//!   for,
//!   which spares the proof's read inside the landing's index lock.
//! - `index_reset_file_reset.rs`:
//!   in-process index update:
//!   the update itself.
//! - `index_reset_file.rs`:
//!   in-process index update:
//!   the landing's follow-up on an index file:
//!   the entry a landing calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // landing_commits/index.ts: one `export * from './file'` per module below.
//! ```
/// In-process index update:
/// the index entries a landing's change list takes,
/// selected in one pass over the entries and the names.
#[cfg(unix)]
pub mod index_reset_selection;

/// In-process index update:
/// a path-limited mixed reset of an index held in memory.
#[cfg(unix)]
pub mod index_reset;

/// In-process index update:
/// the names Git refuses under its protection settings,
/// which the reset leaves to Git.
#[cfg(unix)]
pub mod index_reset_path_names;

/// In-process index update:
/// the choice of where a new entry's stat data comes from,
/// and the trait a proof implements.
#[cfg(unix)]
pub mod index_reset_worktree_stat_source;

/// In-process index update:
/// the bounds,
/// the seams a control changes the file at and what one path asks.
#[cfg(target_os = "linux")]
pub mod index_reset_worktree_stat_request;

/// In-process index update:
/// the proofs that a file holds the commit's bytes and did not move while it
/// was read.
#[cfg(target_os = "linux")]
pub mod index_reset_worktree_stat_proofs;

/// In-process index update:
/// the worktree a landing holds open and proves every path against.
#[cfg(target_os = "linux")]
pub mod index_reset_worktree_stat_landing;

/// In-process index update:
/// the worktree's stat data for a path the reset writes,
/// recorded only where the file provably holds the commit's bytes.
#[cfg(target_os = "linux")]
pub mod index_reset_worktree_stat;

/// In-process index update:
/// the trees a path-limited reset reads.
#[cfg(unix)]
pub mod index_reset_tree;

/// In-process index update:
/// the lock proof,
/// the temporary file and the file mode of the landing's private index.
#[cfg(target_os = "linux")]
pub mod index_reset_publish;

/// In-process index update:
/// the bounds,
/// the checksums and the names the landing's update reads.
#[cfg(target_os = "linux")]
pub mod index_reset_file_names_and_checksums;

/// In-process index update:
/// the layout,
/// the settings and the objects the update reads around the index file.
#[cfg(target_os = "linux")]
pub mod index_reset_file_surroundings;

/// In-process index update:
/// the index file read,
/// and the attribute directories its entries name.
#[cfg(target_os = "linux")]
pub mod index_reset_file_reading;

/// In-process index update:
/// the stat data the index the commit was staged through already recorded for a path whose file it can vouch for,
/// which spares the proof's read inside the landing's index lock.
#[cfg(target_os = "linux")]
pub mod index_reset_worktree_stat_carried;

/// In-process index update:
/// the update itself.
#[cfg(target_os = "linux")]
pub mod index_reset_file_reset;

/// In-process index update:
/// the landing's follow-up on an index file.
#[cfg(target_os = "linux")]
pub mod index_reset_file;

/// Index files real Git wrote,
/// for the controls of the readers and writers;
/// never part of the release executable.
#[cfg(test)]
#[cfg(target_os = "linux")]
pub(crate) mod index_reset_support_probe;
