//! What:
//!  Replays the committed `fixtures/service-measurement` corpus against the Rust measurement modules
//!  and ports the reference scratch and service controls.
//! Why:
//!  every captured value,
//!  event order,
//!  error message and cleanup behavior is a durable oracle of the TypeScript reference.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const fixture of fixtures) for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Paired measure loop cases with fixed clocks and stand-in commands.
#[path = "measure_git_fixture_cases/measure_git_measure_cases.rs"]
mod measure_git_measure_cases;
/// Program CLI rejection and report cases.
#[path = "measure_git_fixture_cases/measure_git_program_cases.rs"]
mod measure_git_program_cases;
/// Root layout and evidence cases.
#[path = "measure_git_fixture_cases/measure_git_root_and_evidence_cases.rs"]
mod measure_git_root_and_evidence_cases;
/// Forwarded scenarios,
/// strace arguments and sample environment cases.
#[path = "measure_git_fixture_cases/measure_git_scenarios_and_git_cases.rs"]
mod measure_git_scenarios_and_git_cases;
/// Scratch holder cases plus the ported scratch removal controls.
#[path = "measure_git_fixture_cases/measure_git_scratch_tests.rs"]
mod measure_git_scratch_tests;
/// Service startup fixtures.
#[path = "measure_git_fixture_cases/measure_git_service_cases.rs"]
mod measure_git_service_cases;
/// Ported service startup and answer controls.
#[path = "measure_git_fixture_cases/measure_git_service_controls.rs"]
mod measure_git_service_controls;
/// Signing key and service answer fixtures.
#[path = "measure_git_fixture_cases/measure_git_service_signing_and_answer_cases.rs"]
mod measure_git_service_signing_and_answer_cases;
/// Sample edit validation,
/// paths and preparation cases.
#[path = "measure_git_fixture_cases/measure_git_shape_cases.rs"]
mod measure_git_shape_cases;
/// Eviction request and shaped repository copy cases.
#[path = "measure_git_fixture_cases/measure_git_shape_repository_cases.rs"]
mod measure_git_shape_repository_cases;
/// Shared fixture reading,
/// fixed clocks and disposable fixture helpers.
#[path = "measure_git_fixture_cases/measure_git_support.rs"]
mod measure_git_support;
/// Timed,
/// setup,
/// repository and signing configuration cases.
#[path = "measure_git_fixture_cases/measure_git_timed_and_repository_cases.rs"]
mod measure_git_timed_and_repository_cases;
