//! What:
//!  Replays the committed installation-step corpora against the Rust port.
//! Why:
//!  Every captured value,
//!  error classification and rejected input is a durable oracle from the TypeScript sources.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const fixture of fixtures) for (const item of fixture.cases) assertReplay(item);
//! ```

use monochromatic_empty_home as _;

/// Replay of `file-operations.json` against file reading and Git common-directory queries.
#[path = "installation_steps_fixture_cases/installation_file_operation_cases.rs"]
mod installation_file_operation_cases;
/// Shared fixture reader and disposable-root helpers.
#[path = "installation_steps_fixture_cases/installation_fixture_support.rs"]
mod installation_fixture_support;
/// Replay of `global-lock.json` against lock paths,
/// rows and repair planning.
#[path = "installation_steps_fixture_cases/installation_global_lock_cases.rs"]
mod installation_global_lock_cases;
/// Replay of `release-version.json` against release metadata and ordering.
#[path = "installation_steps_fixture_cases/installation_release_cases.rs"]
mod installation_release_cases;
/// Replay of `steps.json` against install steps,
/// timing and journal formatting.
#[path = "installation_steps_fixture_cases/installation_step_cases.rs"]
mod installation_step_cases;
