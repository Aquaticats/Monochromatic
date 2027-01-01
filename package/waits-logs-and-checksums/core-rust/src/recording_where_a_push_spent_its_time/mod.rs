//! The record of where one push of the commit service spent its time.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `push_step_clock.rs`:
//!   the clock of one push,
//!   the steps it is charged to,
//!   and the word about `git-lfs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // recording_where_a_push_spent_its_time/index.ts
//! ```

/// The clock of one push.
pub mod push_step_clock;

/// The controls of the clock,
/// and the reading of a push's line that the service's controls share.
#[cfg(any(test, feature = "test-only-switches"))]
pub mod push_step_clock_tests;
