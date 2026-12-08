//! What:
//! Exact repository path bytes as the operating system takes them,
//! and as text for messages.
//! Why:
//! A path that is not UTF-8 keeps its bytes to the last call that writes them,
//! so the two spellings of one path stand together.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `paths_as_exact_bytes.rs`:
//!   exact repository path bytes as the operating system takes them,
//!   and as text for messages.
//!
//! In TS you’d write (pseudocode):
//! ```ts
//! // saving_files_so_a_crash_leaves_no_half_file/index.ts: one `export * from './file'` per module below.
//! ```

/// Exact repository path bytes as the operating system takes them,
/// and as text for messages.
pub mod paths_as_exact_bytes;
