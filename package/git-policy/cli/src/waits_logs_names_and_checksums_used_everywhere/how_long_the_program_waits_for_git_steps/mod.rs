//! The kinds of Git step, the longest waits, and the push deadline setting.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `an_engine_failure_exit_code.rs`:
//!   the status a usage,
//!   configuration or wrapper failure ends with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how_long_the_program_waits_for_git_steps/index.ts: one `export * from './file'` per module below.
//! ```
/// The status a usage,
/// configuration or wrapper failure ends with.
pub mod an_engine_failure_exit_code;
