//! Exported constants and bounds of the gate verdict readers.
//!
//! These are the values `fixtures/gate-verdicts/verdict/constants.json` freezes
//! from the TypeScript modules at the capture revision.

/// Text the gate's log carries on its last line,
/// followed by the run's status.
///
/// What:
///     `&str` is a borrowed static view of the marker text;
///     the `String` sibling would allocate on every read.
/// Why:
///     the writer and the verdict reader share one spelling of the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateExitStatusMarker = 'gate-exit-status=';
/// ```
pub const GATE_EXIT_STATUS_MARKER: &str = "gate-exit-status=";

/// Milliseconds between two looks when the caller names no interval.
///
/// What:
///     `u64` holds a non-negative millisecond count;
///     the `u32` sibling would be narrower than a long gate deadline.
/// Why:
///     a full gate logs for the better part of an hour,
///     so twenty seconds is the default polling interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const defaultVerdictPollMilliseconds = 20_000;
/// ```
pub const DEFAULT_VERDICT_POLL_MILLISECONDS: u64 = 20_000;

/// How many interesting log lines a verdict prints at most.
///
/// What:
///     `usize` indexes a slice;
///     the `u32` sibling would need casts at slice operations.
/// Why:
///     forty lines hold a run's failures when they are few and the tail is where the summary and failures stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const verdictLineLimit = 40;
/// ```
pub const VERDICT_LINE_LIMIT: usize = 40;

/// How many of a log's last lines a wait without a verdict prints.
///
/// What:
///     `usize` counts lines for slicing;
///     its sibling `u32` would be cast at the slice.
/// Why:
///     the tail carries one failure and the line under it for a run that died.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const noVerdictTailLines = 30;
/// ```
pub const NO_VERDICT_TAIL_LINES: usize = 30;

/// The sentence printed when no Rust checks were started beside a gate.
///
/// What:
///     `&str` is a static borrowed literal;
///     its `String` sibling would allocate each time the sentence prints.
/// Why:
///     a gate started by hand has no checks,
///     and the line says that absence is the gate's own rather than a defect of the verdict command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const noChecksStartedSentence =
///   'no Rust checks were started beside this gate, so their answer is missing: a gate started by hand, or by a command that does not start them, has none.';
/// ```
pub const NO_CHECKS_STARTED_SENTENCE: &str = "no Rust checks were started beside this gate, so their answer is missing: a gate started by hand, or by a command that does not start them, has none.";

/// The checks this package starts when nothing names others.
/// Each is one Pants command of its own:
/// one command over several of them cancels the others when one fails.
/// Every one but the three `lint.types` is a target of `test.unit` in `package/git-policy/cli/BUILD`,
/// which the test below this list holds them to.
/// The fuzz and bench packages are compiled here because they use public items of the wrapper:
/// on 2026-12-25 a moved constant broke the fuzz package in a release this gate had passed.
///
/// What:
///     `&[&str]` is a borrowed slice of borrowed static task names;
///     the `Vec<String>` sibling would allocate each entry and owner.
/// Why:
///     the verdict prints one line for each of these tasks when none started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const recordedCheckTasks = [
///   '//package/git-policy/cli:format.rust.check',
///   '//package/git-policy/cli.container-tests:test',
///   '//package/git-policy/cli.e2e:test',
///   '//package/git-policy/cli.mutation:test',
///   '//package/git-policy/cli:lint.types',
///   '//package/git-policy/cli.fuzz:lint.types',
///   '//package/git-policy/cli.bench:lint.types',
/// ];
/// ```
pub const RECORDED_CHECK_TASKS: &[&str] = &[
    "//package/git-policy/cli:format.rust.check",
    "//package/git-policy/cli.container-tests:test",
    "//package/git-policy/cli.e2e:test",
    "//package/git-policy/cli.mutation:test",
    "//package/git-policy/cli:lint.types",
    "//package/git-policy/cli.fuzz:lint.types",
    "//package/git-policy/cli.bench:lint.types",
];

/// What a gate's answers folder and checks log add to the gate's own name.
///
/// What:
///     `&str` is a borrowed static suffix.
/// Why:
///     the folder and unit name derivations share one spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const answersDirectorySuffix = '-ts-checks';
/// ```
pub const ANSWERS_DIRECTORY_SUFFIX: &str = "-ts-checks";

/// Name of the record that says a gate's checks were started.
///
/// What:
///     `&str` is a borrowed static file name.
/// Why:
///     the writer and reader use the same name beside each gate's answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const startedAnswerFileName = 'started.json';
/// ```
pub const STARTED_ANSWER_FILE_NAME: &str = "started.json";

/// Name of the record that says how a gate's checks ended.
///
/// What:
///     `&str` is a borrowed static file name.
/// Why:
///     the reader tells a running checks unit from an ended one by this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const endedAnswerFileName = 'ended.json';
/// ```
pub const ENDED_ANSWER_FILE_NAME: &str = "ended.json";

/// Schema version every check answer record carries.
///
/// What:
///     `u64` holds the small non-negative schema number;
///     `u8` would need casts at JSON framing.
/// Why:
///     a reader of a later shape can tell the two apart,
///     as the TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const checkAnswersSchemaVersion = 1;
/// ```
pub const CHECK_ANSWERS_SCHEMA_VERSION: u64 = 1;

/// Prefix of every mutation campaign evidence name.
///
/// What:
///     `&str` is a borrowed static prefix.
/// Why:
///     the gate proof distinguishes campaign evidence from gate evidence by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const campaignPrefix = 'native-mutation-';
/// ```
pub const CAMPAIGN_PREFIX: &str = "native-mutation-";

/// Exit status of a refusal a person can act on.
///
/// What:
///     `i32` matches the process exit status type;
///     siblings `u8` or `u32` would be cast at the process boundary.
/// Why:
///     the verdict command answers one when no verdict arrived or a refusal was raised.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateRefusalExitCode = 1;
/// ```
pub const GATE_REFUSAL_EXIT_CODE: i32 = 1;

/// Exit status when a verdict arrived but a check is red or missing.
///
/// What:
///     `i32` matches the process exit status type.
/// Why:
///     a gate's own answer is not green while a check beside it failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const checkFailedExitCode = 2;
/// ```
pub const CHECK_FAILED_EXIT_CODE: i32 = 2;

/// Milliseconds in one second.
///
/// What:
///     `u64` holds the conversion factor;
///     `u32` would need casts when multiplied by a deadline in seconds.
/// Why:
///     command deadlines arrive in seconds and the wait reads milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const millisecondsPerSecond = 1_000;
/// ```
pub const MILLISECONDS_PER_SECOND: u64 = 1_000;

/// The release gate's container bounds,
/// with the three values the fixture holds.
///
/// What:
///     `GateContainerLimits` is a copyable record of memory text,
///     CPU count and process bound.
///     Its siblings would be a tuple (unreadable at call sites) or a borrowed struct (would need lifetimes).
/// Why:
///     the constants fixture records these bounds beside the reader bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateContainerLimits = { memory: '4g', cpus: 4, pidsLimit: 1024 };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GateContainerLimits {
    /// The container memory bound text.
    pub memory: &'static str,
    /// The container's CPU count.
    pub cpus: u64,
    /// The container's process count bound.
    pub pids_limit: u64,
}

/// The gate's own container bounds.
///
/// What:
///     a `GateContainerLimits` constant holding `4g`,
///     four CPUs and 1024 processes.
/// Why:
///     the constants fixture fixes these three values for the port.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateContainerLimits = { memory: '4g', cpus: 4, pidsLimit: 1024 };
/// ```
pub const GATE_CONTAINER_LIMITS: GateContainerLimits = GateContainerLimits {
    memory: "4g",
    cpus: 4,
    pids_limit: 1024,
};
