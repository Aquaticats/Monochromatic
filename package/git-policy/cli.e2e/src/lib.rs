//! Git wrapper end-to-end tests.
//!
//! Replays a fixed concurrent schedule and verifies child effects against the wrapper's command definitions.
//! See the accepted comparison and removal protocol in `doc/planning/git-policy-cli-typescript-to-rust.md`.

/// What:
///  JavaScript text held as exact UTF-16 code units,
///  including unpaired surrogates.
/// Why:
///  Seeded labels may contain lone surrogates that Rust valid Unicode strings cannot hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JavaScriptText = readonly number[];
/// ```
pub mod seeded_random_javascript_text;
/// What:
///  JavaScript number spelling and whitespace trimming for seed validation and parsing.
/// Why:
///  Captured error messages and seed text follow ECMAScript number and trim rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // String(value); text.trim();
/// ```
pub(crate) mod seeded_random_number_text;
/// What:
///  The replayable Mulberry32 generator,
///  FNV-1a child-seed derivation and seed text parsing.
/// Why:
///  One printed seed must replay every scenario decision and match the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createSeededRandom, deriveSeed, parseSeed } from './seeded-random-fixture.ts';
/// ```
pub mod seeded_random;
/// What:
///  Seeded start offsets,
///  interleaved operation schedules and fault timing.
/// Why:
///  Concurrent workloads draw their schedules from the seeded source in a fixed order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planStartOffsets, interleaveSequences, planFaultOffset } from './seeded-schedule-fixture.ts';
/// ```
pub mod seeded_schedule;
/// What:
///  The observation records consumed by the pure concurrency invariant checker.
/// Why:
///  The checker reads typed content,
///  attempt,
///  auxiliary,
///  repository and violation records without touching Git or processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { RunObservation, Violation } from './invariant-model-fixture.ts';
/// ```
pub mod commit_invariants_observation;
/// What:
///  The pure invariant checker for one scenario run.
/// Why:
///  It turns a complete observation into ordered violations for the scenario verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { checkInvariants, describeContent, sameContent } from './invariant-fixture.ts';
/// ```
pub mod commit_invariants_checker;
/// What:
///  The pure scenario verdict over invariant violations.
/// Why:
///  Ordinary scenarios and positive controls need separate pass decisions without starting a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { judge } from './scenario-model-fixture-the-scenario-types.ts';
/// ```
pub mod commit_invariants_verdict;
