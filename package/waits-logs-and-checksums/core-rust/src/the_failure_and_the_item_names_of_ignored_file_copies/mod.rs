//! Holds the words every other file of the ignored-file copy shares:
//! the one failure type with its complete message,
//! the process that owns an item written into the item's own name,
//! and the prefix every private stage container's name begins with.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_copy_error.rs`:
//!   the one failure type of the linked-worktree ignored-state copy and its diagnostics.
//! - `worktree_copy_owner.rs`:
//!   the process that owns one item of a copy transaction,
//!   written into the item's name,
//!   and the proof that it still runs.
//! - `worktree_copy_stage_prefix.rs`:
//!   the prefix every private stage container's name begins with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_failure_and_the_item_names_of_ignored_file_copies/index.ts: one `export * from './file'` per module below.
//! ```
/// The one failure type of the linked-worktree ignored-state copy and its diagnostics.
pub mod worktree_copy_error;

/// The prefix every private stage container's name begins with.
pub mod worktree_copy_stage_prefix;

/// The process that owns one item of a copy transaction,
/// written into the item's name,
/// and the proof that it still runs.
#[cfg(unix)]
pub mod worktree_copy_owner;

/// The owner of a process that really started and was then killed,
/// a fixture of the controls beside it.
#[cfg(any(test, feature = "test-only-switches"))]
pub mod the_copy_owner_of_a_process_that_was_killed;
