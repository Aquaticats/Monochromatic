//! What:
//! The re-exports of the steps of a lean-folder run that sweep profile directories,
//! run records
//! and toolchains.
//! Why:
//! The units pass lives in `lean_units_pass.rs` so the memory filter has room under the code-line budget,
//! and callers keep naming `lean_run_steps`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { UnitsPass, UnitsTriggers, sweepAndCap, sweepAndCapWith } from './lean-units-pass.ts';
//! export { runToolchains } from './lean-run/toolchain-step.ts';
//! export { runRecords } from './lean-run/record-step.ts';
//! ```

/// Re-exports the run-record retention step.
pub use crate::lean_run::record_step::run_records;
/// Re-exports the toolchain step.
pub use crate::lean_run::toolchain_step::run_toolchains;
/// Re-exports the units pass and the triggers that make it read every profile directory.
pub use crate::lean_units_pass::{
    UnitsPass,
    UnitsTriggers,
    sweep_and_cap,
    sweep_and_cap_with,
};

/// The tests of where the age rule meets a pass.
#[cfg(test)]
#[path = "lean_age_pass_tests.rs"]
mod lean_age_pass_tests;
