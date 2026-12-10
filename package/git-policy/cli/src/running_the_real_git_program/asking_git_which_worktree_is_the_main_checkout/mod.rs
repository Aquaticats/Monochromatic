//! Asks real Git,
//! in one query,
//! which worktree of a repository is the main checkout,
//! replaying the command line's global options so a `-C` chain and `--git-dir` apply as they will for the forwarded command,
//! and reads that answer from the first stanza of the NUL-separated listing it printed.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `repo_read_main_worktree.rs`:
//!   the one query for the worktree a repository's shared settings belong to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // asking_git_which_worktree_is_the_main_checkout/index.ts: one `export * from './file'` per module below.
//! ```
/// The one query for the worktree a repository's shared settings belong to.
pub mod repo_read_main_worktree;
