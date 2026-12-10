//! Holds the plain values a merge's steps hand each other:
//! the command line read into the shape the wrapper may complete,
//! the input,
//! the outcome and the limits of a run,
//! the record of a person's own uncommitted work,
//! and whether another merge is open in this checkout,
//! read without starting Git.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `merge_isolation_a_merge_that_is_open.rs`:
//!   the merge another command left open in this checkout:
//!   the `MERGE_HEAD` it wrote,
//!   the object names that file holds,
//!   and the look a caller makes when it must not write under it.
//! - `merge_isolation_carry_parts.rs`:
//!   the person's own work in the paths a merge changes:
//!   what the worktree and the index held,
//!   as the record and a ref of its own keep it.
//! - `merge_options.rs`:
//!   the `git merge` command lines the wrapper completes in isolation,
//!   those it leaves to native Git,
//!   and which of those commands act on the merge that is already open rather than merge anything.
//! - `merge_isolation_run_types.rs`:
//!   the values an isolated merge passes between its steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_merge_command_line_its_values_and_the_record_of_a_persons_work/index.ts: one `export * from './file'` per module below.
//! ```
/// The `git merge` command lines the wrapper completes in isolation,
/// and those it leaves to native Git.
pub mod merge_options;

/// The person's own work in the paths a merge changes:
/// what the worktree and the index held,
/// as the record
///  and a ref of its own keep it.
pub mod merge_isolation_carry_parts;

/// The merge another command left open in this checkout:
/// its `MERGE_HEAD`,
/// the object names that file holds,
/// and the look a caller makes when it must not write under it.
pub mod merge_isolation_a_merge_that_is_open;

/// The values an isolated merge passes between its steps.
pub mod merge_isolation_run_types;
