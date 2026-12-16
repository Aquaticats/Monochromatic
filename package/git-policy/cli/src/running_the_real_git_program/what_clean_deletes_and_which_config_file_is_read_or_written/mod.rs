//! Reads one `git clean` or `git config` form into the change it would make:
//! the paths a clean's own dry run says it deletes,
//! whole nested repositories included,
//! and the file a config form reads or writes with the values it writes.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `command_clean_nested_repositories.rs`:
//!   which nested Git repositories a clean's two dry runs say it would delete.
//! - `command_clean.rs`:
//!   the Git 2.56.0 option table of `git clean` and its deletion facts.
//! - `command_config.rs`:
//!   the form and file scope of a `git config` region.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // what_clean_deletes_and_which_config_file_is_read_or_written/index.ts: one `export * from './file'` per module below.
//! ```
/// The Git 2.56.0 option table of `git clean` and its deletion facts.
pub mod command_clean;

/// Which nested Git repositories a clean's two dry runs say it would delete.
pub mod command_clean_nested_repositories;

/// The form and file scope of a `git config` region.
pub mod command_config;
