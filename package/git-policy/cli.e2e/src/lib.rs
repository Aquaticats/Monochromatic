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
///  JavaScript array slice endpoint rules shared by the trace replay planners.
/// Why:
///  Content editing and window selection both follow `Array.prototype.slice` clamping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Array.prototype.slice(start, end)
/// ```
pub(crate) mod trace_replay_array_slice;
/// What:
///  The boundary records for committed trace changes that trace replay reads.
/// Why:
///  The commit-shape miner owns parsing and document validation;
///  replay modules consume these typed records only.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CommitShape, CommitShapeTrace, ShapeChange } from './commit-shape-trace-fixture.ts';
/// ```
pub mod trace_replay_committed_shapes;
/// What:
///  Deterministic synthetic text and binary content for trace replay.
/// Why:
///  Replayed files need canonical bytes and a seeded generator order matching TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as contentFixture from './content-fixture.ts';
/// ```
pub mod trace_replay_content;
/// What:
///  Seeded selection of replayable trace commits and trace path naming.
/// Why:
///  Replay windows are consecutive eligible commits chosen by one seeded draw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectTraceWindow, tracePath } from './trace-replay-fixture.ts';
/// ```
pub mod trace_replay_window;
/// What:
///  Pure planning of trace commits into operations and seed files.
/// Why:
///  Replay needs named paths,
///  staged additions,
///  selected commit paths and first-reference seeds in window order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { planTraceOperations } from './trace-replay-fixture.ts';
/// ```
pub mod trace_replay_planning;
/// What:
///  Pure path claims and blocker decisions of trace execution.
/// Why:
///  Created paths,
///  removed paths and which claim signal to await are pure functions of planned operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { blockerOf, createdPaths, removedPaths } from './trace-execution-fixture.ts';
/// ```
pub mod trace_replay_execution;
/// What:
///  Test-only reading of the committed trace-schedule reference corpus.
/// Why:
///  Fixture-driven tests share one parser for captures,
///  typed boundary records and expected windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test fixture JSON readers
/// ```
#[cfg(test)]
pub(crate) mod trace_replay_fixture_reading;
/// What:
///  Test-only parsing of fixture trace shapes and planned operations.
/// Why:
///  Captured trace rows become the typed boundary and plan records tests compare against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test fixture record JSON readers
/// ```
#[cfg(test)]
pub(crate) mod trace_replay_fixture_records;
