//! What:
//!  The time bounds and poll spacing shared by the guest script helpers.
//! Why:
//!  The host's `mvm` calls share one bound,
//!  the guest's own timeout fires one margin before it,
//!  and the detached launcher waits in whole seconds for its start record.
//!  Captured from `package/git-policy/cli/bin/mvm-guest-bounds.ts` and
//!  `package/git-policy/cli/bin/mvm-guest-command-line.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { HOST_COMMAND_TIMEOUT_MS } from './mvm-guest-bounds.ts';
//! ```

/// Milliseconds one host command may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOST_COMMAND_TIMEOUT_MS = 120_000;
/// ```
pub const HOST_COMMAND_TIMEOUT_MS: i64 = 120_000;

/// Milliseconds the copy of a script into a machine may take.
///
/// It is the first call to a new machine,
/// so it also waits until the provider lets a connection through,
/// which `mvm` bounds itself.
/// On 2026-12-27 a machine in Google's `asia-south2` took more than two minutes for that,
/// and a release gate ended on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_COPY_TIMEOUT_MS = HOST_COMMAND_TIMEOUT_MS * 4;
/// ```
pub const FIRST_COPY_TIMEOUT_MS: i64 = HOST_COMMAND_TIMEOUT_MS * 4;

/// Seconds the guest's own `timeout` fires before `mvm`'s kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GUEST_TIMEOUT_MARGIN_SECONDS = 60;
/// ```
pub const GUEST_TIMEOUT_MARGIN_SECONDS: i64 = 60;

/// Milliseconds in one second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLISECONDS_PER_SECOND = 1_000;
/// ```
pub const MILLISECONDS_PER_SECOND: i64 = 1_000;

/// How long the launcher waits in whole seconds for its start record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_START_RECORD_WAIT_SECONDS = HOST_COMMAND_TIMEOUT_MS / MILLISECONDS_PER_SECOND / 2;
/// ```
pub const STEP_START_RECORD_WAIT_SECONDS: i64 =
    HOST_COMMAND_TIMEOUT_MS / MILLISECONDS_PER_SECOND / 2;

/// Seconds between two looks for the start record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_START_RECORD_POLL_SECONDS = 1;
/// ```
pub const STEP_START_RECORD_POLL_SECONDS: i64 = 1;

/// How often the host looks again for a detached script's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POLL_INTERVAL_MS = 15_000;
/// ```
pub const POLL_INTERVAL_MS: i64 = 15_000;

/// The launcher's status when its step file never recorded its own start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP_START_NEVER_RECORDED_STATUS = 3;
/// ```
pub const STEP_START_NEVER_RECORDED_STATUS: i32 = 3;

/// The first word of the line a detached guest script writes when it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENDED_MARK = 'DONE=';
/// ```
pub const ENDED_MARK: &str = "DONE=";
