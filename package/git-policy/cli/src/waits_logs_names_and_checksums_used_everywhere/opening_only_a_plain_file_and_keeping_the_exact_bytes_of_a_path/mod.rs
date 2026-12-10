//! Opens and writes a file only when the thing at the name is a plain one,
//! and keeps a path's bytes exact for Git and for the text a person reads.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `paths_as_exact_bytes.rs`:
//!   exact repository path bytes as the operating system takes them,
//!   and as text for messages.
//! - `plain_file.rs`:
//!   reading a file only when it is a plain one:
//!   never waiting for a writer,
//!   never following a link,
//!   never past a limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path/index.ts: one `export * from './file'` per module below.
//! ```
/// Reading a file only when it is a plain one:
/// never waiting for a writer,
/// never following a link,
/// never past a limit.
pub mod plain_file;

/// Exact repository path bytes as the operating system takes them,
/// and as text for messages.
pub mod paths_as_exact_bytes;
