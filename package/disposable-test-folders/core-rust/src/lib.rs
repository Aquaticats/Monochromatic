//! What:
//!  Test support a program's own tests use,
//!  and nothing a release ships.
//! Why:
//!  A test that is written once and run by more than one program needs a folder no other test reads,
//!  a helper process that dies with the test that started it,
//!  and a place to keep what a child printed;
//!  this crate is that half of a suite.
//!  It names no part of any program that uses it:
//!  every value a program would read is handed in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index.ts: export * from './folders_child_processes_and_sinks_a_test_throws_away/mod';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The one folder of this crate,
/// whose index names its files in the order one may use the next.
pub mod folders_child_processes_and_sinks_a_test_throws_away;
