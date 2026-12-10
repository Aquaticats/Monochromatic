//! Reads the hooks a repository sets and warns about hooks in the hooks folder.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `hooks_set_in_git_settings.rs`:
//!   the configured external hooks,
//!   read from the configuration snapshot.
//! - `warning_about_hooks_in_the_hooks_folder.rs`:
//!   the non-blocking warning for a configured `core.hooksPath`,
//!   decided from the configuration snapshot alone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // hooks_a_repository_configures/index.ts: one `export * from './file'` per module below.
//! ```
/// The configured external hooks,
/// read from the snapshot,
/// and the loud report that none runs.
pub mod hooks_set_in_git_settings;

/// The non-blocking warning for a configured `core.hooksPath`,
/// decided from the configuration snapshot alone.
pub mod warning_about_hooks_in_the_hooks_folder;
