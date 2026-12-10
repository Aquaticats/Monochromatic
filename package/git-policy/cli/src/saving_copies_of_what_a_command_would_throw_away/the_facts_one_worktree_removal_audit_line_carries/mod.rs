//! Gathers the facts one audit line carries about a `git worktree remove`:
//! the directory it names,
//! whether the person forced it,
//! the commit the removed worktree's `HEAD` held,
//! and how many tracked paths differed,
//! read under a bound.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `worktree_audit.rs`:
//!   the facts one audit line of a removed worktree carries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the_facts_one_worktree_removal_audit_line_carries/index.ts: one `export * from './file'` per module below.
//! ```
/// The facts one audit line of a removed worktree carries.
pub mod worktree_audit;
