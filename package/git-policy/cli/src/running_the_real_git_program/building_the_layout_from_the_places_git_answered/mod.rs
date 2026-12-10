//! Builds the layout of a repository whose places Git has already answered,
//! from the two directory names and the worktree top it gave,
//! the object format read from the shared directory's own configuration file,
//! and the prefix below the top,
//! so a command line that names its repository with `--git-dir`,
//! `--work-tree`,
//! `-c` or a `GIT_` variable needs no walk up from a directory.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `repo_read_layout_from_identity.rs`:
//!   the layout of a repository whose places Git already answered,
//!   built from those places without a Git start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // building_the_layout_from_the_places_git_answered/index.ts: one `export * from './file'` per module below.
//! ```
pub mod repo_read_layout_from_identity;
