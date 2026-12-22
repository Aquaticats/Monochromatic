//! Shared helpers for the placement report controls.
//!
//! The guards stay separate from the cases that call them,
//! so each allowed input and each planted defect is read by one function.

pub mod companion_deadline_guard;
pub mod decided_row_suggestion;
pub mod fixture_trees;
pub mod live_repository_readings;
