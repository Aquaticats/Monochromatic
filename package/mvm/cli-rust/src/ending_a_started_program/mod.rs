//! What:
//!     Ends a started program the one way every command shares,
//!     when a deadline passes or an ending signal came.
//! Why:
//!     Beam create,
//!     container create and a Hyper-V exec each stopped what they started,
//! and one shared ending keeps their waits,
//!     kept output and signal alike.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `the_signal_that_came.rs`:
//!   Records the first ending signal a person or a script sends to this program,
//!   and ends this program by that same signal when asked.
//! - `ending_everything_it_started.rs`:
//!   Ends one started child and every process below it.
//! - `waiting_for_a_started_program.rs`:
//!   Waits for one started program's answer,
//!   ending everything it started at its deadline or when an ending signal came,
//! - `running_a_program_that_ends_on_a_signal.rs`:
//!   Runs one configured program with its words and a deadline that an ending signal also ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // ending-a-started-program/index.ts: one export per file in this folder.
//! ```

/// Ends one started child and every process below it.
pub(crate) mod ending_everything_it_started;
/// Runs one configured program with its words and a deadline that an ending signal also ends.
pub(crate) mod running_a_program_that_ends_on_a_signal;
/// Records the first ending signal a person or a script sends to this program,
/// and ends this program by that same signal when asked.
pub(crate) mod the_signal_that_came;
/// Waits for one started program's answer,
/// ending everything it started at its deadline or when an ending signal came,
pub(crate) mod waiting_for_a_started_program;
