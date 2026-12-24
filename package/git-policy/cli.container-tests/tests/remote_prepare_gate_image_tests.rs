//! Gate image bounds,
//! pull,
//! base,
//! context and build tests with fake backends.

#[path = "remote_prepare_gate_image_support/mod.rs"]
mod support;

#[path = "remote_prepare_gate_image_cases/pull_cases.rs"]
mod pull_cases;

#[path = "remote_prepare_gate_image_cases/build_cases.rs"]
mod build_cases;

#[path = "remote_prepare_gate_image_cases/failed_build_cases.rs"]
mod failed_build_cases;
