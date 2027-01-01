//! Reads one Git setting the way Git does:
//! the `core.fsync` words turned into the components Git flushes,
//! and one value's bytes read as the boolean,
//! the integer or the plain path `git config --type` prints.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `which_parts_git_flushes_to_disk.rs`:
//!   git's `core.fsync` value read into the components it flushes.
//! - `config_snapshot_value_conversions.rs`:
//!   one configuration value's bytes read as the type a lookup asks for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_one_git_setting_the_way_git_reads_it/index.ts: one `export * from './file'` per module below.
//! ```
/// Git's `core.fsync` value read into the components it flushes.
pub mod which_parts_git_flushes_to_disk;

/// One configuration value's bytes read as the type a lookup asks for.
pub mod config_snapshot_value_conversions;
