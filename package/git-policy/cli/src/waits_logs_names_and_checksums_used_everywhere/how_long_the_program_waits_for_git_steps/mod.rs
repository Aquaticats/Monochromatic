//! The kinds of Git step, the longest waits, and the push deadline setting.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `current_step_record.rs`:
//!   the record a run keeps of the write it is inside when that write is never ended,
//!   the detail that says what the write does,
//!   and the step file that tells waiting clients what the service is stuck in.
//! - `an_engine_failure_exit_code.rs`:
//!   the status a usage,
//!   configuration or wrapper failure ends with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // how_long_the_program_waits_for_git_steps/index.ts: one `export * from './file'` per module below.
//! ```
/// The record a run keeps of the write it is inside when that write is never ended,
/// the detail that says what the write does,
/// and the step file that tells waiting clients what the service is stuck in.
pub mod current_step_record;

/// The status a usage,
/// configuration or wrapper failure ends with.
pub mod an_engine_failure_exit_code;
