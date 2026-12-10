//! Reads and writes the index file Git keeps in the hidden `.git` folder, with its extensions.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `subvolume_index_rewrite_contract.rs`:
//!   what a caller of the index stat rewrite supplies and reads back.
//! - `subvolume_index_bytes.rs`:
//!   reading a Git index file's header,
//!   entries,
//!   extensions and checksum length.
//! - `subvolume_index_file_stat_fields.rs`:
//!   the stat fields an index entry stores,
//!   read from a file and compared with what an entry recorded.
//! - `subvolume_index_file_options.rs`:
//!   what a refresh of one index is told,
//!   how it ended,
//!   and the repository's hash length.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_and_writing_the_index_file_of_git/index.ts: one `export * from './file'` per module below.
//! ```
/// What a caller of the index stat rewrite supplies and reads back.
#[cfg(target_os = "linux")]
pub mod subvolume_index_rewrite_contract;

/// Reading a Git index file's header,
/// entries,
/// extensions and checksum length.
#[cfg(target_os = "linux")]
pub mod subvolume_index_bytes;

/// The stat fields an index entry stores,
/// read from a file and compared with what an entry recorded.
#[cfg(target_os = "linux")]
pub mod subvolume_index_file_stat_fields;

/// What a refresh of one index is told,
/// how it ended,
/// and the repository's hash length.
#[cfg(target_os = "linux")]
pub mod subvolume_index_file_options;
