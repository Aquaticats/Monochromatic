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
//! - `folder_and_record_ownership.rs`:
//!   the account that owns a folder,
//!   where a folder stands against its private mode,
//!   and whether an open record belongs to that account.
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

/// The account that owns a folder,
/// where a folder stands against its private mode,
/// and whether an open record belongs to that account.
pub(crate) mod folder_and_record_ownership;

/// Exact repository path bytes as the operating system takes them,
/// and as text for messages.
pub mod paths_as_exact_bytes;
