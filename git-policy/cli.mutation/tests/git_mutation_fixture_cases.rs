//! What:
//!  Replay the committed Git mutation option and launch fixtures against the Rust port.
//! Why:
//!  Every captured accepted and rejected input from the TypeScript source is a durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Replay of the container campaign preparation.
#[path = "git_mutation_fixture_cases/container.rs"]
mod container;
/// Check of the container manifest's optional and extra fields.
#[path = "git_mutation_fixture_cases/container_manifest.rs"]
mod container_manifest;
/// Replay of the native mutation option helpers.
#[path = "git_mutation_fixture_cases/options.rs"]
mod options;
/// Replay of the parallel launch preparation.
#[path = "git_mutation_fixture_cases/parallel.rs"]
mod parallel;
/// Recording launcher stand-in for the parallel launch cases.
#[path = "git_mutation_fixture_cases/parallel_recording_launcher.rs"]
mod parallel_recording_launcher;
/// Replay of the pass-one selection.
#[path = "git_mutation_fixture_cases/pass_one.rs"]
mod pass_one;
/// Shared fixture reading and sample crate materialization.
#[path = "git_mutation_fixture_cases/support.rs"]
mod support;
