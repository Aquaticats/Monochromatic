//! The record of where one push of the commit service spent its time.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recording_where_a_push_spent_its_time/index.ts
//! ```

/// The controls of the clock,
/// and the reading of a push's line that the service's controls share.
#[cfg(test)]
pub(crate) mod push_step_clock_tests;
