//! Reads and writes the index file Git keeps in the hidden `.git` folder,
//! with its extensions.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `compressed_bitmaps.rs`:
//!   in-process index update:
//!   Git's EWAH bitmap,
//!   for the untracked-cache and fsmonitor extensions.
//! - `finding_bytes_in_a_slice.rs`:
//!   byte searches the index readers share:
//!   first position of a byte,
//!   a leading run,
//!   any non-zero byte.
//! - `cache_tree_extension.rs`:
//!   in-process index update:
//!   the cache-tree extension.
//! - `resolve_undo_extension.rs`:
//!   in-process index update:
//!   the resolve-undo extension.
//! - `stat_fields_of_an_entry.rs`:
//!   in-process index update:
//!   stat fields and Git's varint.
//! - `file_system_monitor_extension.rs`:
//!   in-process index update:
//!   the fsmonitor extension.
//! - `per_entry_flags.rs`:
//!   a read of the assume-unchanged,
//!   skip-worktree and intent-to-add marks of an index file,
//!   and of the paths the intent-to-add entries name.
//!   Declared after `index_stat`,
//!   whose varint a version 4 entry's strip count is read with.
//! - `subvolume_index_bytes.rs`:
//!   reading a Git index file's header,
//!   entries,
//!   extensions and checksum length.
//! - `subvolume_index_file_options.rs`:
//!   what a refresh of one index is told,
//!   how it ended,
//!   and the repository's hash length.
//! - `subvolume_index_rewrite_contract.rs`:
//!   what a caller of the index stat rewrite supplies and reads back.
//! - `subvolume_index_file_stat_fields.rs`:
//!   the stat fields an index entry stores,
//!   read from a file and compared with what an entry recorded.
//! - `untracked_cache_extension.rs`:
//!   in-process index update:
//!   the untracked-cache extension as directories,
//!   and its invalidation.
//! - `reading_and_writing_the_untracked_cache.rs`:
//!   in-process index update:
//!   reading and writing the untracked-cache extension.
//! - `the_whole_index_in_memory.rs`:
//!   in-process index update:
//!   a whole index file read into entries and kept extensions.
//! - `whole_index_reader.rs`:
//!   one linear pass over an index file,
//!   keeping both trailing hashes current.
//! - `whole_index_structure.rs`:
//!   walking an index file's entries and extensions as its bytes are read.
//! - `whole_index_judged_from_the_file.rs`:
//!   judging whether an index file is whole,
//!   cut or cannot be judged.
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

/// Byte searches the index readers share:
/// first position of a byte,
/// a leading run,
/// any non-zero byte.
pub mod finding_bytes_in_a_slice;

/// In-process index update:
/// stat fields and Git's varint.
pub mod stat_fields_of_an_entry;

/// A read of the assume-unchanged,
/// skip-worktree and intent-to-add marks of an index file,
/// and of the paths the intent-to-add entries name.
///  Declared after `index_stat`,
/// whose varint a version 4 entry's strip count is read with.
pub mod per_entry_flags;

/// In-process index update:
/// Git's EWAH bitmap,
/// for the untracked-cache and fsmonitor extensions.
pub mod compressed_bitmaps;

/// In-process index update:
/// the cache-tree extension.
pub mod cache_tree_extension;

/// In-process index update:
/// the resolve-undo extension.
pub mod resolve_undo_extension;

/// In-process index update:
/// the untracked-cache extension as directories,
/// and its invalidation.
pub mod untracked_cache_extension;

/// In-process index update:
/// reading and writing the untracked-cache extension.
pub mod reading_and_writing_the_untracked_cache;

/// In-process index update:
/// the fsmonitor extension.
pub mod file_system_monitor_extension;

/// In-process index update:
/// a whole index file read into entries and kept extensions.
pub mod the_whole_index_in_memory;

/// Reading an index file once,
/// keeping both trailing hashes current
/// and walking its entries and extensions.
#[cfg(target_os = "linux")]
pub(crate) mod whole_index_reader;

/// Walking an index file's entries and extensions as its bytes are read.
#[cfg(target_os = "linux")]
pub(crate) mod whole_index_structure;

/// Judging whether an index file is whole,
/// cut or cannot be judged,
/// in one linear pass.
#[cfg(target_os = "linux")]
pub mod whole_index_judged_from_the_file;
