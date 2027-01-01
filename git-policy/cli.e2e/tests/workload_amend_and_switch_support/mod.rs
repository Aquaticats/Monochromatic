//! What:
//!  Shared support for the amend and branch-switch workload fixture controls.
//! Why:
//!  The captured corpus tests share one fixture reader,
//!  disposable repository builder,
//!  sterile process and scripted amend reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as support from './workload-amend-and-switch-support/mod.ts';
//! ```

/// Expose expectation,
/// rejection,
/// ledger and invocation comparisons.
/// What:
///     `assert_captured_case` checks one actual replay result against its fixture case.
/// Why:
///     Every captured case shares the same comparison routine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as assertions from './assertions.ts';
/// ```
#[path = "assertions.rs"]
pub(crate) mod assertions;

/// Expose the replay process behavior controls.
/// What:
///     `ReplayConfig` carries scripted outcomes and failure injection words.
/// Why:
///     The process and reader stand-ins read one typed control record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as config from './config.ts';
/// ```
#[path = "config.rs"]
pub(crate) mod config;

/// Expose fixture reading and normalization helpers.
/// What:
///     These helpers load the corpus,
///     normalize placeholders and build repository option JSON values.
/// Why:
///     Tests compare typed records through the same normalized shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as fixture from './fixture.ts';
/// ```
#[path = "fixture.rs"]
pub(crate) mod fixture;

/// Expose the sterile replay process stand-in.
/// What:
///     `ReplayProcess` implements `ConcurrentWorkerProcess` with scripted outcomes.
/// Why:
///     Workload controls run without a live service or real child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as process from './process.ts';
/// ```
#[path = "process.rs"]
pub(crate) mod process;

/// Expose the scripted amend evidence reader.
/// What:
///     `FixtureAmendReads` implements `ObservationRepositoryReads`.
/// Why:
///     The amend expectation runs against moved and unmoved scripted landing facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as reader from './reader.ts';
/// ```
#[path = "reader.rs"]
pub(crate) mod reader;

/// Expose the shared invocation recorder.
/// What:
///     `InvocationRecorder` stores process and simulated read specifications.
/// Why:
///     The tests compare one combined invocation log against the captured fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as recorder from './recorder.ts';
/// ```
#[path = "recorder.rs"]
pub(crate) mod recorder;

/// Expose the disposable repository and environment builder.
/// What:
///     `fresh_root` and `build_repository` create isolated scenario roots and records.
/// Why:
///     Workloads receive complete repository fields and environments like TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as repository from './repository.ts';
/// ```
#[path = "repository.rs"]
pub(crate) mod repository;

/// Expose shared scenario inputs,
/// object name builders and the empty trace builder.
/// What:
///     Constants and helpers keep replay and rejection cases on one input set.
/// Why:
///     Jitter,
///     text sizes and fake object names must match the captured corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as scenarioInputs from './scenario-inputs.ts';
/// ```
#[path = "scenario_inputs.rs"]
pub(crate) mod scenario_inputs;

/// Expose the settled running-process handle.
/// What:
///     `ReplayRunning` implements `RunningWorkerProcess` with a fixed outcome.
/// Why:
///     Scripted starts settle immediately without spawning a child.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as running from './running.ts';
/// ```
#[path = "running.rs"]
pub(crate) mod running;
