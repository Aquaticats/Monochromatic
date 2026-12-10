//! Reads Git's settings files and proves what they say at startup.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `configuration_scopes_scan.rs`:
//!   in-process repository reads:
//!   proof that no configuration scope sets `core.bare` or `core.worktree`.
//! - `merged_configuration_listing.rs`:
//!   in-process repository reads:
//!   the merged configuration listing with includes and environment entries.
//! - `repo_read_config_value_words.rs`:
//!   the words a configuration value may be spelled with:
//!   the booleans,
//!   the per-driver and per-remote names,
//!   the `color.grep.<slot>` slots and the color and attribute words.
//! - `repo_read_config_key_kinds_table.rs`:
//!   the configuration keys whose value is a plain boolean,
//!   any text,
//!   or a path.
//! - `kinds_of_configuration_values.rs`:
//!   the kinds of value a configuration key takes,
//!   and the lookup from a key to its kind.
//! - `repo_read_config_typed_value_spellings.rs`:
//!   the spelling of each typed value Git reads silently:
//!   a boolean,
//!   a number with its unit letters,
//!   a color,
//!   and a ref name or a word from a list.
//! - `typed_configuration_values.rs`:
//!   in-process repository reads:
//!   proof that every configuration value Git types at startup is one Git accepts silently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // reading_git_settings_from_files/index.ts: one `export * from './file'` per module below.
//! ```
/// In-process repository reads:
/// proof that no configuration scope sets `core.bare` or `core.worktree`.
pub mod configuration_scopes_scan;

/// The spelling of each typed value Git reads silently:
/// a boolean,
/// a number with its unit letters,
/// a color,
/// and a ref name or a word from a list.
pub mod repo_read_config_typed_value_spellings;

/// In-process repository reads:
/// proof that every configuration value Git types at startup is one Git accepts silently.
pub mod typed_configuration_values;

/// The words a configuration value may be spelled with:
/// the booleans,
/// the per-driver and per-remote names,
/// the `color.grep.<slot>` slots and the color and attribute words.
pub mod repo_read_config_value_words;

/// The configuration keys whose value is a plain boolean,
/// any text,
/// or a path.
pub mod repo_read_config_key_kinds_table;

/// The kinds of value a configuration key takes,
/// and the lookup from a key to its kind.
pub mod kinds_of_configuration_values;

/// In-process repository reads:
/// the merged configuration listing with includes and environment entries.
pub mod merged_configuration_listing;
