//! What:
//! What the library `safe-file-saving` does,
//! in the folders its files take while it still lives inside this crate:
//! a file saved so a crash never leaves half of it,
//! private scratch folders and random names,
//! and paths cleaned up by their text.
//! Why:
//! The plan lifts this library out whole at step 10,
//! so its folders are already the ones it takes with it,
//! and its first folder lands here when a file of this crate leaves for it.
//!
//! Child folders,
//! each using only child folders listed before it:
//!
//! - `waits_logs_names_and_checksums_used_everywhere/opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/`
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // safe_file_saving/index.ts: one `export * from './child'` per child folder below.
//! ```

pub mod saving_files_so_a_crash_leaves_no_half_file;
