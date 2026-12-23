//! What:
//!     The current Unix time in seconds as an error value.
//! Why:
//!     Stored rules compare against a time passed in,
//!     and the service needs the same clock value from one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function nowUnixSeconds(): number
//! export function unixSecondsFromSystemTime(time: Date): number
//! ```

/// What:
///     `std::time::SystemTime` is the wall clock time of this machine.
///     Its sibling `Instant` measures elapsed time and cannot name a calendar moment.
/// Why:
///     Rules end at a Unix time,
///     which is a moment on the wall clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Date()` gives the wall clock time.
/// ```
use std::time::SystemTime;
/// What:
///     `std::time::UNIX_EPOCH` is the 1970-01-01T00:00:00Z starting point Unix time counts from.
/// Why:
///     Converting a system time to seconds measures from this exact point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNIX_EPOCH = new Date(0);
/// ```
use std::time::UNIX_EPOCH;

/// What:
///     `crate::error::AccessError` is this crate's error value.
/// Why:
///     A clock set before 1970 cannot make a positive Unix time and is reported as an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;

/// What:
///     `clock_error` turns a clock conversion failure into the crate's error value.
/// Why:
///     Both the before-1970 and overflow failures share the same operation name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clockError(error: Error): AccessError { return new AccessError('reading the system clock', String(error)); }
/// ```
fn clock_error<E: std::fmt::Display>(error: E) -> AccessError {
    return AccessError::new("reading the system clock", error.to_string());
}

/// What:
///     `unix_seconds_from_system_time` turns one system time into signed seconds since 1970.
///     `i64` is the width rule-core's expiry uses and covers times before 1970 and after 2038;
///     its siblings `u32` and `u32` could not.
/// Why:
///     Passing the time in makes the conversion testable on any platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unixSecondsFromSystemTime(time: Date): number
/// ```
pub fn unix_seconds_from_system_time(time: SystemTime) -> Result<i64, AccessError> {
    // `duration_since` gives elapsed time or an error when the clock is before 1970.
    let elapsed = time.duration_since(UNIX_EPOCH).map_err(clock_error)?;
    // `as_secs` returns `u64`; `i64::try_from` refuses a value too large for the signed width.
    let seconds: i64 = i64::try_from(elapsed.as_secs()).map_err(clock_error)?;
    return Ok(seconds);
}

/// What:
///     `now_unix_seconds` reads this machine's wall clock and returns signed Unix seconds.
/// Why:
///     The service passes this value into rule-core's expiry checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nowUnixSeconds(): number { return unixSecondsFromSystemTime(new Date()); }
/// ```
pub fn now_unix_seconds() -> Result<i64, AccessError> {
    // `SystemTime::now()` reads the operating system's current wall clock.
    let now: SystemTime = SystemTime::now();
    return unix_seconds_from_system_time(now);
}

/// What:
///     `mod tests` declares `src/clock_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its controls fix the expected numbers against the Unix epoch and check that a time before 1970 keeps the system message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `clock_tests.rs` beside `clock.rs`.
/// ```
#[cfg(test)]
#[path = "clock_tests.rs"]
mod tests;
