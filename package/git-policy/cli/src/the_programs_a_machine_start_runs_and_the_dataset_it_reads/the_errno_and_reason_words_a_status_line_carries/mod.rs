//! Holds the closed sets of errno names and reason words a status line's words come from,
//! with the reverse lookup that turns a call's number into its name and the rule that a number the tables omit stays unnamed.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `probe_errno_names.rs`:
//!   the closed errno and reason vocabularies.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const status = gitWorktreeCloneMountHandler.run(['start-probe']); // the mode writes /run/git-worktree-clone-mount-probe/result
//! ```
/// The closed errno and reason vocabularies.
pub mod probe_errno_names;
