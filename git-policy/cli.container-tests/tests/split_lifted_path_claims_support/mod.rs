//! What:
//!  Shared helpers for the split lifted path claims reference corpus tests.
//! Why:
//!  Each case materializes a disposable tree,
//!  runs one public operation and compares the normalized TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod split_lifted_path_claims_support;
//! ```

#[path = "direct_cases.rs"]
mod direct_cases;
#[path = "environment.rs"]
mod environment;
#[path = "fixture_index_tests.rs"]
mod fixture_index_tests;
#[path = "fixture_tree.rs"]
mod fixture_tree;
#[path = "normalization.rs"]
mod normalization;
#[path = "pure_requests.rs"]
mod pure_requests;
#[path = "reference_cases_paths.rs"]
mod reference_cases_paths;
#[path = "reference_cases_pure.rs"]
mod reference_cases_pure;
#[path = "reference_cases_readings.rs"]
mod reference_cases_readings;
#[path = "request_values.rs"]
mod request_values;
#[path = "runner.rs"]
mod runner;
#[path = "tree_requests.rs"]
mod tree_requests;
#[path = "typescript_cases.rs"]
mod typescript_cases;

pub use runner::check_case;
