//! The kinds of Git step,
//! the longest waits,
//! and the push deadline setting.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `an_engine_failure_exit_code.rs`:
//!   the status a usage,
//!   configuration or wrapper failure ends with.
//!
//! - `longest_waits.rs`:
//!   the longest the wrapper waits for each thing it waits for,
//!   with the measurement beside each number.
//!
//! - `how_long_a_push_may_show_nothing.rs`:
//!   the deadline a push may show nothing for,
//!   its default and the patience a push runs under.
//!
//! - `kinds_of_git_step.rs`:
//!   the classes of Git step a commit starts for itself,
//!   with the bound and the notice grace of each.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how_long_the_program_waits_for_git_steps/index.ts: one `export * from './file'` per module below.
//! ```
/// The status a usage,
/// configuration or wrapper failure ends with.
pub mod an_engine_failure_exit_code;

/// Controls for a push that waits for a slow server while connected,
/// on probes that hold sockets and on Git over HTTP.
#[cfg(test)]
mod push_wait_tests;

/// The classes of Git step a commit starts for itself,
/// with the bound and the notice grace of each.
pub mod kinds_of_git_step;

/// The deadline a push may show nothing for,
/// its default and the patience a push runs under,
///  which the program reads and hands to the clock above.
pub mod how_long_a_push_may_show_nothing;

/// The longest the wrapper waits for each thing it waits for,
/// with the measurement beside each number.
pub mod longest_waits;
