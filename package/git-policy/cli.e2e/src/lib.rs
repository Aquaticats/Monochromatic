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
///  The environment snapshot and defaults the hook and editor helper executables read.
/// Why:
///  Typed environment reads keep helper behavior testable with fixture values and an injected clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.env and process.cwd()
/// ```
pub mod commit_helper_program_environment;
/// What:
///  Marker files and bounded release waits shared by the hook and editor helpers.
/// Why:
///  Holds and releases pin interleavings and both programs share the same polling and timeout rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // markers/token.point and its hold and release files
/// ```
pub mod commit_helper_marker_barrier;
/// What:
///  Hook config names,
///  registration arguments and helper program installation.
/// Why:
///  The concurrent suite registers config hooks and installs its three executable helpers per scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './hook-program-fixture.ts'
/// ```
pub mod commit_helper_hook_program;
/// What:
///  The hook helper executable's recorded behavior.
/// Why:
///  Git runs it as a config hook and its log,
///  markers,
///  trailer and lint-staged sequence are captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // HOOK_PROGRAM
/// ```
pub mod commit_helper_hook_that_records_and_can_hold;
/// What:
///  The options that make a commit open the scripted editor.
/// Why:
///  Scenarios pass `-e` and `GIT_EDITOR`,
///  optionally with the trailer flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './editor-attempt-fixture.ts'
/// ```
pub mod commit_helper_editor_attempt;
/// What:
///  The holding editor helper executable's recorded behavior.
/// Why:
///  Git runs it as `GIT_EDITOR` and it holds or times out before writing the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // HOLDING_EDITOR_PROGRAM
/// ```
pub mod commit_helper_editor_that_holds_until_released;
/// What:
///  The scripted editor helper executable's recorded behavior.
/// Why:
///  Git runs it as `GIT_EDITOR` and it marks two points while rewriting the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SCRIPTED_EDITOR_PROGRAM
/// ```
pub mod commit_helper_editor_that_marks_two_points;
/// What:
///  Expectations that configured hooks are not run and warn on every commit.
/// Why:
///  The suite holds the no-external-hook contract with a canary log and warning events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './hooks-ignored-fixture.ts'
/// ```
pub mod commit_helper_hooks_ignored;
