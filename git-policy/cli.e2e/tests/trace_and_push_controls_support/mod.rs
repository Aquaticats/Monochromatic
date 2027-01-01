//! What:
//!  Shared support for the trace and push integration controls.
//! Why:
//!  Fixture readers,
//!  disposable repositories,
//!  the recording process stand-in and each focused control live in one folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // imports of the fixture readers and trace/push controls
//! ```

/// Expose the typed fixture readers and disposable repository helpers.
/// What:
///     `fixture_cases` reads the committed reference files and materializes work records.
/// Why:
///     Every control compares its answer with one captured TypeScript input and output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as fixtureCases from './fixture_cases.ts';
/// ```
#[path = "fixture_cases.rs"]
pub(crate) mod fixture_cases;

/// Expose the parser-to-anonymizer gitlink control.
/// What:
///     `gitlink_controls` parses the captured raw gitlink log and anonymizes it.
/// Why:
///     The parser and trace model must agree on mode `160000` without a blob size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as gitlinkControls from './gitlink_controls.ts';
/// ```
#[path = "gitlink_controls.rs"]
pub(crate) mod gitlink_controls;

/// Expose the push-record wait controls.
/// What:
///     `push_wait_controls` checks terminal current-branch records and empty work directories.
/// Why:
///     Both running-wait branches must be observed through the real wait entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as pushWaitControls from './push_wait_controls.ts';
/// ```
#[path = "push_wait_controls.rs"]
pub(crate) mod push_wait_controls;

/// Expose the claim recovery count control.
/// What:
///     `claim_recovery_controls` checks a claimed push with one try beside unclaimed maintenance with zero tries.
/// Why:
///     Unclaimed maintenance must not require a recovery count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as claimRecoveryControls from './claim_recovery_controls.ts';
/// ```
#[path = "claim_recovery_controls.rs"]
pub(crate) mod claim_recovery_controls;

/// Expose the staging queue throw and panic controls.
/// What:
///     `staging_queue_controls` checks that a failed command releases the next staging turn.
/// Why:
///     Both an error return and a panic must drop the turn and let the next command run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as stagingQueueControls from './staging_queue_controls.ts';
/// ```
#[path = "staging_queue_controls.rs"]
pub(crate) mod staging_queue_controls;

/// Expose the recording process stand-in for trace staging controls.
/// What:
///     `recording_process` implements the worker process traits with deterministic barriers.
/// Why:
///     Trace staging event order must be observed without a child process or a sleep race.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as recordingProcess from './recording_process.ts';
/// ```
#[path = "recording_process.rs"]
pub(crate) mod recording_process;

/// Expose the trace staging and commit-order control.
/// What:
///     `trace_staging_controls` runs two staging operations through `run_trace_operations`.
/// Why:
///     A commit must start before the last add ends while two adds remain serialized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as traceStagingControls from './trace_staging_controls.ts';
/// ```
#[path = "trace_staging_controls.rs"]
pub(crate) mod trace_staging_controls;
