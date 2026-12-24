//! When the levels measured so far are due to be written into the folder.
//!
//! One write adds to the facts file,
//! and a drive that only knows whole files sends all of it again.
//! So the wait between two writes grows with the file:
//! ten times what a link of 10 Mbit/s needs to send it,
//! which keeps such a link busy for a tenth of the time.
//! A player that is killed loses what it measured since the last write and no more.

/// Import the type of a length of time.
/// What:
///     `Duration` is a length of time (seconds and nanoseconds),
///     from Rust's standard library.
///     Its sibling `Instant` is a point on a clock that only runs forward.
/// Why:
///     The rule compares how long ago the last write was with how long to wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, a number of milliseconds: const wait: number = 2_000;
/// ```
use std::time::Duration;

/// The speed of the link the wait is computed for.
/// It is a choice and not a measurement of the drive,
/// which the player cannot make.
const ASSUMED_LINK_BITS_PER_SECOND: u64 = 10_000_000;

/// How many times as long as one upload takes the player waits before the next write.
/// Also a choice:
/// ten keeps the assumed link busy a tenth of the time.
const WAIT_PER_UPLOAD_TIME: u64 = 10;

/// What:
///     `Duration::from_secs(5 * 60)` is five minutes.
/// Why:
///     A folder that refused the last write is asked again,
///     but not after every song of a small library:
///     each refusal wakes a warning and looks at the folder.
pub const WAIT_AFTER_A_FAILED_WRITE: Duration = Duration::from_secs(5 * 60);

/// What:
///     `fn wait_between_writes(file_bytes: u64) -> Duration`,
///     the wait after a write of a file that will have `file_bytes` bytes.
///     `u64` is an unsigned 64-bit whole number (not `u32`,
///     which ends at 4 GB).
/// Why:
///     Small libraries write every few seconds,
///     a million songs about every half hour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitBetweenWrites(fileBytes: bigint): number
/// ```
pub fn wait_between_writes(file_bytes: u64) -> Duration {
    // What:     `saturating_mul` multiplies and stays at the largest number instead of wrapping around.
    //           Microseconds keep the fraction of a second that seconds would cut off.
    // Why:      bits to send, times the waits per upload, divided by the bits a second.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const micros = (fileBytes * 8n * WAIT_PER_UPLOAD_TIME * 1_000_000n) / ASSUMED_LINK_BITS_PER_SECOND;
    // ```
    let micros: u64 = file_bytes.saturating_mul(8 * WAIT_PER_UPLOAD_TIME * 1_000_000) / ASSUMED_LINK_BITS_PER_SECOND;
    // What:     `return` hands the value back to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return micros / 1000;
    // ```
    return Duration::from_micros(micros);
}

/// What:
///     `fn write_is_due(file_bytes, since_last_write: Option<Duration>, last_write_failed) -> bool`.
///     `Option<Duration>` is either `Some(duration)` or `None`,
///     TS's `number | undefined`;
///     `None` says nothing was written since the folder was opened.
/// Why:
///     The time is handed in,
///     so a test of the rule waits for nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeIsDue(fileBytes: bigint, sinceLastWrite?: number, lastWriteFailed: boolean): boolean
/// ```
pub fn write_is_due(
    file_bytes: u64,
    since_last_write: Option<Duration>,
    last_write_failed: bool,
) -> bool {
    // What:     `let Some(since) = ... else` takes the value out, or leaves the function when there is none.
    // Why:      The first level of an opening is written at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sinceLastWrite === undefined) return true;
    // ```
    let Some(since) = since_last_write else {
        return true;
    };
    // What:     `mut` makes the variable changeable.
    // Why:      A refused folder is asked less often.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let wait = waitBetweenWrites(fileBytes); if (lastWriteFailed) wait = Math.max(wait, WAIT_AFTER_A_FAILED_WRITE);
    // ```
    let mut wait: Duration = wait_between_writes(file_bytes);
    if last_write_failed {
        wait = wait.max(WAIT_AFTER_A_FAILED_WRITE);
    }
    return since >= wait;
}
