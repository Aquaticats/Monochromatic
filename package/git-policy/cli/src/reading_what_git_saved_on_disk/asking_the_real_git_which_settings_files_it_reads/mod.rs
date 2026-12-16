//! Asks the real Git executable which system configuration file and which system attributes file it compiles in,
//! says why when it printed none,
//! and keeps each answer beside the cache of that executable's version.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `git_system_config_asking.rs`:
//!   the question one real Git executable is asked about a file it compiles in,
//!   and the reason when it printed none.
//! - `git_system_config.rs`:
//!   the system configuration file a real Git executable reads,
//!   learned once per executable identity.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // asking_the_real_git_which_settings_files_it_reads/index.ts: one `export * from './file'` per module below.
//! ```
/// The question one real Git executable is asked about a file it compiles in,
/// and the reason when it printed none.
pub mod git_system_config_asking;

/// The system configuration file a real Git executable reads,
/// learned once per executable identity.
pub mod git_system_config;
