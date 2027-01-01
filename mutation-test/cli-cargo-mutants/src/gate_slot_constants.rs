//! What:
//!  Fixed defaults,
//!  protocol values and executable names of the gate slot limiter.
//! Why:
//!  Options,
//!  notices and legacy-lock probes share one spelling of every flag and bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { defaultSlotCount, slotNiceAdjustment, flockProgram, ... } from './constants.ts';
//! ```

/// Re-export the lock directory environment name for gate slot callers.
pub use crate::mutation_arguments_constants::LOCK_DIRECTORY_ENVIRONMENT_VARIABLE as GATE_SLOT_DIRECTORY_VARIABLE;
/// Re-export the slot count environment name for gate slot callers.
pub use crate::mutation_arguments_constants::SLOT_COUNT_ENVIRONMENT_VARIABLE as GATE_SLOT_COUNT_VARIABLE;

/// What:
///  Number of campaign containers allowed on the host at once by default.
///  `u64` is chosen over `u32` because parsed whole-number options use `u64`
///  and over `f64` because a slot count is a whole number.
/// Why:
///  Every launcher shares this default cap unless another count is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultSlotCount = 6;
/// ```
pub const DEFAULT_SLOT_COUNT: u64 = 6;

/// What:
///  Priority adjustment that puts a slotted command behind interactive work.
///  `i32` matches the process nice adjustment type (siblings `u8`,
///  `i64`).
/// Why:
///  The gate runs every command at the lowest priority it can request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slotNiceAdjustment = 19;
/// ```
pub const SLOT_NICE_ADJUSTMENT: i32 = 19;

/// What:
///  Exit status the legacy-lock probe reports when another process holds the lock.
///  `i32` matches process exit statuses (siblings `u8`,
///  `u64`).
/// Why:
///  That status is distinct from `flock`'s own error and conflict statuses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slotConflictExitCode = 200;
/// ```
pub const SLOT_CONFLICT_EXIT_CODE: i32 = 200;

/// What:
///  Longest milliseconds a full gate waits before trying every slot again.
///  `u64` holds millisecond durations without a sign (siblings `f64`,
///  `u32`).
/// Why:
///  A holder that died makes no filesystem event,
///  so the wait still rechecks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultPollIntervalMs = 15_000;
/// ```
pub const DEFAULT_POLL_INTERVAL_MS: u64 = 15_000;

/// What:
///  Milliseconds between repeated waiting notices.
///  `u64` is shared with the parsed option value (siblings `f64`,
///  `u32`).
/// Why:
///  A long wait reports holders at a steady interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultNoticeIntervalMs = 10_000;
/// ```
pub const DEFAULT_NOTICE_INTERVAL_MS: u64 = 10_000;

/// What:
///  Milliseconds a gate waits in silence before its first notice.
///  `u64` matches the other millisecond option values (siblings `f64`,
///  `u32`).
/// Why:
///  Brief contention between healthy gates prints nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noticeGraceMs = 1_000;
/// ```
pub const NOTICE_GRACE_MS: u64 = 1_000;

/// What:
///  Directory under the scratch folder that holds host-wide slot claims.
///  `&str` borrows static text (sibling `String`).
/// Why:
///  Every launcher on the host shares this directory name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lockDirectorySegment = 'gate-slots';
/// ```
pub const LOCK_DIRECTORY_SEGMENT: &str = "gate-slots";

/// What:
///  Name of the `flock` program that probes the earlier release's lock.
///  `&str` avoids needless allocation (sibling `String`).
/// Why:
///  The legacy lock probe invokes the system utility by this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const flockProgram = 'flock';
/// ```
pub const FLOCK_PROGRAM: &str = "flock";

/// What:
///  Name of the `nice` program that lowers a slotted command's priority.
///  `&str` avoids allocation (sibling `String`).
/// Why:
///  The gated command starts through `nice` with the lowest adjustment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const niceProgram = 'nice';
/// ```
pub const NICE_PROGRAM: &str = "nice";

/// What:
///  Exit status reported for a command that cannot be started.
///  `i32` matches the process status return value (siblings `u8`,
///  `u64`).
/// Why:
///  Shells use the same status and the gate exits with its command's status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandNotFoundStatus = 127;
/// ```
pub const COMMAND_NOT_FOUND_STATUS: i32 = 127;

/// What:
///  Offset a shell adds to a signal number in a command's exit status.
///  `i32` holds the status arithmetic (siblings `u8`,
///  `u64`).
/// Why:
///  A command ended by a signal reports its signal as a shell-like status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalStatusBase = 128;
/// ```
pub const SIGNAL_STATUS_BASE: i32 = 128;

/// What:
///  Milliseconds between looks at whether a command's process group has emptied.
///  `u64` sizes a sleep duration (siblings `f32`,
///  `usize`).
/// Why:
///  After a forwarded termination the gate waits for every worker without busy spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const groupLookIntervalMs = 100;
/// ```
pub const GROUP_LOOK_INTERVAL_MS: u64 = 100;

/// What:
///  Most attempts a probe or hold makes while the path keeps naming another file.
///  `u32` counts loop rounds (siblings `usize`,
///  `u64`).
/// Why:
///  A path that keeps being replaced must stop with a refusal rather than loop forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mostProbeAttempts = 3;
/// ```
pub const MOST_PROBE_ATTEMPTS: u32 = 3;

/// What:
///  Most claim rounds taken while other commands keep moving first.
///  `u32` counts retry rounds (siblings `usize`,
///  `u64`).
/// Why:
///  A contention storm stops with a clear error instead of looping forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mostRounds = 64;
/// ```
pub const MOST_CLAIM_ROUNDS: u32 = 64;

/// What:
///  Maximum bytes read from one claim file.
///  `usize` matches buffer lengths (siblings `u32`,
///  `u64`).
/// Why:
///  A claim file is tiny and an oversized or non-regular file must not exhaust memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimReadLimit = 4_096;
/// ```
pub const CLAIM_READ_LIMIT: usize = 4_096;

/// What:
///  Mode of a newly published claim file,
///  readable and writable by its owner only.
///  `u32` holds Unix mode bits (siblings `u16`,
///  `i32`).
/// Why:
///  Claim files live in a shared scratch directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimMode = 0o600;
/// ```
pub const CLAIM_FILE_MODE: u32 = 0o600;

/// What:
///  Mode of a legacy lock file created by a gate.
///  `u32` holds Unix mode bits (siblings `u16`,
///  `i32`).
/// Why:
///  The earlier release created lock files with the usual permission mask.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lockFileMode = 0o666;
/// ```
pub const LOCK_FILE_MODE: u32 = 0o666;
