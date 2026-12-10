//! Writes the whole index file as Git's own `do_write_index` writes it for the plain case:
//! the version Git picks,
//! every entry with its stat data and flags,
//! the cache-tree,
//! resolve-undo,
//! untracked-cache and file-watch extensions in Git's order,
//! and the trailing checksum.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `index_full_write.rs`:
//!   in-process index update:
//!   a whole index file written as Git writes it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // writing_the_whole_index_file_as_git_writes_it/index.ts: one `export * from './file'` per module below.
//! ```
/// In-process index update:
/// a whole index file written as Git writes it.
pub mod index_full_write;
