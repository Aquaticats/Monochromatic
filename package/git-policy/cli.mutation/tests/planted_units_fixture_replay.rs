//! Replay the captured planted-units fixtures against the Rust port.
//!
//! What:
//!  Loads each committed case file and runs the ported unit state,
//!  coordination variable,
//!  plan and launch functions on its input.
//! Why:
//!  The captured TypeScript behavior is the durable oracle for the port.

use monochromatic_empty_home as _;

#[path = "planted_units_test_support/planted_units_fixture_io.rs"]
mod planted_units_fixture_io;

#[path = "planted_units_test_support/planted_units_options_and_records.rs"]
mod planted_units_options_and_records;

#[path = "planted_units_test_support/planted_units_launch_runner.rs"]
mod planted_units_launch_runner;

#[path = "planted_units_cases/planted_units_unit_state_cases.rs"]
mod planted_units_unit_state_cases;

#[path = "planted_units_cases/planted_units_control_units_cases.rs"]
mod planted_units_control_units_cases;

#[path = "planted_units_cases/planted_units_parallel_helper_cases.rs"]
mod planted_units_parallel_helper_cases;

#[path = "planted_units_cases/planted_units_parallel_launch_cases.rs"]
mod planted_units_parallel_launch_cases;
