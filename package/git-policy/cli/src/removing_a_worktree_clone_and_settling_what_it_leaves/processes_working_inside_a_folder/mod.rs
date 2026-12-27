//! Tells whether any process is working inside one folder,
//! what one read of a process answers,
//! the words a person reads about a process that keeps a worktree,
//! the suffix a deleted descriptor target carries,
//! and the parents and children of this command whose command lines keep no worktree.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_process_inside_deleted_suffix.rs`:
//!   the suffix the kernel appends to a descriptor's target after the file is unlinked.
//! - `worktree_process_inside_answers.rs`:
//!   the answers one read of a process gives,
//!   and the words a person reads about the process that keeps a worktree.
//! - `worktree_process_inside_parents_and_children_of_this_command.rs`:
//!   the programs that led to this command and those it started,
//!   whose command lines keep no worktree.
//! - `worktree_process_inside.rs`:
//!   whether any process is working inside a folder,
//!   which keeps a landed worktree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // processes_working_inside_a_folder/index.ts: one `export * from './file'` per module below.
//! ```
/// The suffix the kernel appends to a descriptor's target after the file is unlinked.
pub mod worktree_process_inside_deleted_suffix;

/// The answers one read of a process gives,
/// and the words a person reads about the process that keeps a worktree.
pub mod worktree_process_inside_answers;

/// The programs that led to this command and those it started.
pub(crate) mod worktree_process_inside_parents_and_children_of_this_command;

/// Whether any process is working inside a folder,
/// which keeps a landed worktree.
pub mod worktree_process_inside;
