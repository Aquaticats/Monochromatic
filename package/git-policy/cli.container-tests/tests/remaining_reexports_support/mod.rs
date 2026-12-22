//! What:
//!  Shared fixture,
//!  runner and named tests for the remaining re-export round six corpus.
//! Why:
//!  One integration test binary replays every captured case through the real
//!  round six function.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod remaining_reexports_support;
//! ```

/// The captured fixture records and index verification.
#[path = "remaining_reexports_fixture.rs"]
pub mod fixture;

/// The real round six runner over captured trees and texts.
#[path = "remaining_reexports_runner.rs"]
pub mod runner;

/// The fixture index digest and shape checks.
#[path = "remaining_reexports_checks.rs"]
mod checks;

/// The named captured TypeScript cases.
#[path = "remaining_reexports_case_tests.rs"]
mod case_tests;
