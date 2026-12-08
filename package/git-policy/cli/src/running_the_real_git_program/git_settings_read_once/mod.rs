//! One read of every Git setting, and which parts Git flushes to disk.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `which_parts_git_flushes_to_disk.rs`:
//!   git's `core.fsync` value read into the components it flushes.
//! - `config_snapshot_value_conversions.rs`:
//!   one configuration value's bytes read as the type a lookup asks for.
//! - `one_read_of_all_git_settings.rs`:
//!   one `git config --list` read,
//!   parsed,
//!   and the lookups the commit path makes against it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // git_settings_read_once/index.ts: one `export * from './file'` per module below.
//! ```
/// Git's `core.fsync` value read into the components it flushes.
pub mod which_parts_git_flushes_to_disk;

/// One `git config --list` read,
/// parsed,
/// and the lookups the commit path makes against it.
pub mod one_read_of_all_git_settings;

/// One configuration value's bytes read as the type a lookup asks for.
pub mod config_snapshot_value_conversions;
