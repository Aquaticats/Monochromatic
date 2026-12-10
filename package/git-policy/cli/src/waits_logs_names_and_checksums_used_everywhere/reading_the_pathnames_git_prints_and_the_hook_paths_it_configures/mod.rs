//! Reads pathnames the way Git prints them:
//! one answer with its line-feed terminator removed,
//! a pathname from raw bytes,
//! the bytes of a file without the line breaks Git strips,
//! and every value of core.hooksPath with the scope it came from and whether the wrapper's own override set it.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `hooks_path_values.rs`:
//!   pathnames as Git prints them,
//!   the answer whether a hooks path is the wrapper's own,
//!   and every value of `core.hooksPath` with its scope.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_the_pathnames_git_prints_and_the_hook_paths_it_configures/index.ts: one `export * from './file'` per module below.
//! ```
/// Pathnames as Git prints them,
/// and every value of `core.hooksPath` with its scope.
pub mod hooks_path_values;
