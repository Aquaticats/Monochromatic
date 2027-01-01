//! Works out,
//! from a worktree's own Git folder,
//! the name that worktree's background commit service answers to,
//! so one service runs per worktree,
//! and the error a Git folder that cannot be reached gives.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_name_a_worktrees_service_instance_answers_to.rs`:
//!   the name one worktree's commit service instance answers to,
//!   and the error a Git directory that cannot be reached gives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // naming_the_commit_service_of_each_worktree_from_its_git_folder/index.ts: one `export * from './file'` per module below.
//! ```
/// The name one worktree's commit service instance answers to,
/// made from that worktree's own Git directory,
/// and the error a Git directory that cannot be reached gives.
pub mod the_name_a_worktrees_service_instance_answers_to;
