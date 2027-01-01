//! What:
//!  What a landed commit still owes the index and the worktree,
//!  and the update that pays it.
//! Why:
//!  A landed commit whose branch moved and whose index update did not finish leaves an obligation
//!  that the commit service and the person's next command both read,
//!  and the merge reads it too before it touches the checkout.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_record_of_an_owed_index_update.rs`:
//!   the index update one landed batch still owes:
//!   its shape,
//!   how a batch's intent becomes one,
//!   and the records a Git directory holds.
//! - `owed_index_entries.rs`:
//!   how the repair reads one entry of a tree or an index,
//!   and the listings it compares.
//! - `service_land_follow_index_reset_git_questions.rs`:
//!   how one step of the index reset asks Git,
//!   on a thread and on the runtime,
//!   and what answer it stands for.
//! - `service_land_follow_index_reset_paths.rs`:
//!   the paths a reset installs,
//!   as the bytes `git reset` reads them:
//!   a pathspec that names one path from the top of the worktree,
//!   a NUL-separated list of them,
//!   and the names that differ between two commits.
//! - `service_land_follow_index_reset.rs`:
//!   the entries a landing installs in the worktree's index:
//!   the paths a commit changed,
//!   the pathspecs a reset reads them as,
//!   and the one step that resets them.
//! - `owed_index_update.rs`:
//!   the record of an index update a landed batch owes,
//!   and the settlement of one whose named index file is gone and whose landing the branch already holds.
//! - `owed_index_settle_before_a_command.rs`:
//!   settles the worktree and index bytes a landed batch still owes before a later command reads them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_a_landed_commit_owes_the_index/index.ts: one `export * from './file'` per module below.
//! ```
/// The index update one landed batch still owes:
/// its shape,
/// how a batch's intent becomes one,
/// and the records a Git directory holds.
pub mod the_record_of_an_owed_index_update;

/// How the repair reads one entry of a tree or an index,
/// and the listings it compares.
pub mod owed_index_entries;

/// How one step of the index reset asks Git,
/// on a thread and on the runtime,
/// and what answer it stands for.
pub mod service_land_follow_index_reset_git_questions;

/// The paths a reset installs,
/// as the bytes `git reset` reads them:
/// a pathspec that names one path from the top of the worktree,
/// a NUL-separated list of them,
/// and the names that differ between two commits.
pub mod service_land_follow_index_reset_paths;

/// The entries a landing installs in the worktree's index:
/// the paths a commit changed,
/// the pathspecs a reset reads them as,
/// and the one step that resets them.
pub mod service_land_follow_index_reset;

/// The record of an index update a landed batch owes,
/// and the settlement of one whose named index file is gone and whose landing the branch already holds.
pub mod owed_index_update;

/// Settles the worktree and index bytes a landed batch still owes before a later command reads them.
pub mod owed_index_settle_before_a_command;
