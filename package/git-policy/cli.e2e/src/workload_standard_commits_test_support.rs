//! What:
//!  Test-only fixture reading,
//!  normalization and native stand-ins for the workload controls.
//! Why:
//!  The support code is split into flat modules so each stays under the file size limit while sharing one path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // test helper module declarations
//! ```
#[path = "workload_standard_commits_test_fixture_support.rs"]
pub(crate) mod fixture_support;
#[path = "workload_standard_commits_test_normalization_support.rs"]
pub(crate) mod normalization_support;
#[path = "workload_standard_commits_test_process_support.rs"]
pub(crate) mod process_support;
#[path = "workload_standard_commits_test_running_support.rs"]
pub(crate) mod running_support;
#[path = "workload_standard_commits_test_connection_support.rs"]
pub(crate) mod connection_support;
