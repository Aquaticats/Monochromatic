//! What:
//!  Shared helpers for the remaining library placement claim controls.
//! Why:
//!  Each control materializes one exact split lifted path claims tree and
//!  compares the real round reading with the captured TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod remaining_library_claims_support;
//! ```

#[path = "cases.rs"]
mod cases;
#[path = "fixture_tree.rs"]
mod fixture_tree;
#[path = "round_readings.rs"]
mod round_readings;
