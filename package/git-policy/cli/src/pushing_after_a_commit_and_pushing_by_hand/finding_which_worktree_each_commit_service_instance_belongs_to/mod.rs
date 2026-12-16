//! Reads this program's own records back to find which worktree a background commit service instance belongs to,
//! and says whether that worktree is certainly gone.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `service_unit_folders_and_the_worktree_of_an_instance.rs`:
//!   the two folders every question about an instance's units is asked of,
//!   which worktree a unit instance belongs to,
//!   and whether that worktree is certainly gone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // finding_which_worktree_each_commit_service_instance_belongs_to/index.ts: one `export * from './file'` per module below.
//! ```
/// The two folders every question about an instance's units is asked of,
/// which worktree a unit instance belongs to,
/// and whether that worktree is certainly gone.
pub mod service_unit_folders_and_the_worktree_of_an_instance;
