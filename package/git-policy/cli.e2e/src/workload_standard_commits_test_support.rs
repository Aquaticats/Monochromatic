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
/// What:
/// `connection_support` holds the native connection observers for the trace workload controls.
/// Why:
/// the controls report immediate settlement or release gated connection waits through this module.
#[path = "workload_standard_commits_test_connection_support.rs"]
pub(crate) mod connection_support;
/// What:
/// `fixture_support` holds the captured fixture records,
/// option parsing and disposable repository layouts.
/// Why:
/// the workload controls read one committed corpus and build the repository record it describes through this module.
#[path = "workload_standard_commits_test_fixture_support.rs"]
pub(crate) mod fixture_support;
/// What:
/// `normalization_support` normalizes ledgers,
/// files and invocations for fixture comparison.
/// Why:
/// the controls compare runs without timing fields or temporary roots through this module.
#[path = "workload_standard_commits_test_normalization_support.rs"]
pub(crate) mod normalization_support;
/// What:
/// `process_support` holds the native process stand-in state and command planning.
/// Why:
/// the controls record deterministic invocations and gates without Node or shell programs through this module.
#[path = "workload_standard_commits_test_process_support.rs"]
pub(crate) mod process_support;
/// What:
/// `running_support` holds the running handle and process-trait implementation of the native stand-in.
/// Why:
/// the controls settle their stand-in commits through the production worker interface this module implements.
#[path = "workload_standard_commits_test_running_support.rs"]
pub(crate) mod running_support;
