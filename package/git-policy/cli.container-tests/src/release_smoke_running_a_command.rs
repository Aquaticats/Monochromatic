//! What:
//!  The answer of one release smoke route and the text a refusal quotes,
//!  plus the bounded one-shot start the archive check uses to unpack with `tar`.
//! Why:
//!  The TypeScript release smoke command runs each route without a shell and records a status,
//!  both output streams,
//!  a timeout flag and a start problem;
//!  its checks and archive diagnostics read that same record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean; problem?: string };
//! function answerTextOf(input: { outcome: GateCommandOutcome }): string
//! function runReleaseSmokeCommand(input: { program: string; args: readonly string[]; deadlineMilliseconds: number }): Promise<GateCommandOutcome>
//! ```

/// What:
///  Imports the one-shot watched run so release smoke children stop at their
///  ceiling and have their pipes read through the shared process library.
///  The sibling shape is calling `std::process::Command::output` directly,
///  which has no ceiling and no output bound.
/// Why:
///  The repository requires program control to use `starting-and-watching-programs/core-rust`,
///  and this is that library's bounded one-shot entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnWatched } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched_within;

/// What:
///  Imports `WatchTerms`,
///  the library's bundle of quiet window,
///  notice cadence,
///  notice sink and the variable and prefix its notices use.
///  The sibling types are `StepBound` and `Cadence`,
///  which do not carry the whole watch configuration.
/// Why:
///  `output_watched_within` needs these terms even when notices go to a sink
///  and the only active bound is the step's ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WatchTerms } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;

/// What:
///  Imports the step bound choices and the ceiling predicate.
///  `StepBound::EndAt` is the one variant this runner uses;
///  the siblings `LeaveRunning` and `Unbounded` describe a write that cannot be ended.
/// Why:
///  Every release smoke route has a deadline,
///  and `is_ceiling` distinguishes a step the ceiling ended from a child the kernel refused to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type StepBound, isCeiling } from '@monochromatic-dev/starting-and-watching-programs';
/// ```
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::{
    StepBound,
    is_ceiling,
};

/// What:
///  Imports the standard process builder and base time type used to start a route and state its deadline.
///  `Command` is the input the library starts;
///  `Duration` is the unit of the step bound,
///  where `u64` milliseconds would be a bare number.
/// Why:
///  The library takes a prepared `std::process::Command` and a `Duration` ceiling,
///  and this runner builds both from the program,
///  arguments and deadline it is given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// // Constraint: `execFile(program, args, { timeout: deadlineMilliseconds })`.
/// ```
use std::process::{
    Command,
    Stdio,
};
/// Import the duration type the runner converts the caller's millisecond deadline into for the watch library.
use std::time::Duration;

/// What:
///  The directory the release smoke step names in notices,
///  which is not a user variable in the TypeScript but is required by the watch library.
/// Why:
///  `WatchTerms` asks every caller for the variable its timeout notice names;
///  this constant keeps that spelling in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEADLINE_VARIABLE = 'NATIVE_RELEASE_SMOKE_DEADLINE';
/// ```
const DEADLINE_VARIABLE: &str = "NATIVE_RELEASE_SMOKE_DEADLINE";

/// What:
///  The text prefix the shared watcher would print before a notice.
///  Its sibling choice would be the program path,
///  which is not stable across machines.
/// Why:
///  Notices are sent to `std::io::sink` here,
///  yet `WatchTerms` still requires a prefix so the library names no program of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MESSAGE_PREFIX = 'native-release-smoke';
/// ```
const MESSAGE_PREFIX: &str = "native-release-smoke";

pub use git_policy_rented_try::bounded_command::{CommandOutcome, run_command};

/// What:
///  Declares the sibling tests for `answerTextOf` and the outcome record.
/// Why:
///  The captured diagnostics quote this summary and its empty-answer branch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './release-smoke-running-a-command.unit.test.ts';
/// ```
#[cfg(test)]
#[path = "release_smoke_running_a_command_tests.rs"]
mod release_smoke_running_a_command_tests;
