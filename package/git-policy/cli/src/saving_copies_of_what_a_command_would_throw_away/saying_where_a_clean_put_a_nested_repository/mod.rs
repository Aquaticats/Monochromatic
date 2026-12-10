//! Says where a clean put the nested Git repositories it moved aside,
//! naming the repository,
//! the place it is now and how to look at it,
//! and gives the rejection that names where a repository still is and every way forward when one could not be moved.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `rule_linked_worktree_nested_repository_messages.rs`:
//!   the notice that names where a clean's nested repository went,
//!   and the rejection when it could not be moved there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // saying_where_a_clean_put_a_nested_repository/index.ts: one `export * from './file'` per module below.
//! ```
/// The notice that names where a clean's nested repository went,
/// and the rejection when it could not be moved there.
pub mod rule_linked_worktree_nested_repository_messages;
