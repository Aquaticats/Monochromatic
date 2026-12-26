//! Two small conversions for pipe calls:
//! a Windows error to its plain number,
//! and a deadline to the milliseconds left.

/// Imports the point of time a wait ends at.
/// What:
///     `Instant` is a point on a clock that never goes back;
///     its sibling `SystemTime` follows the clock on the wall,
///     which somebody can change.
/// Why:
///     `remaining_millis` measures from now to such a point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: performance.now() returns a number.
/// ```
use std::time::Instant;

/// What:
///     `win32_code` extracts the low 16-bit Win32 error number from a `windows` crate error.
/// Why:
///     Windows error codes arrive wrapped in an HRESULT,
///     and comparisons need the plain number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function win32Code(error: Error): number { return (error.hresult as number) & 0xffff; }
/// ```
pub(crate) fn win32_code(error: &windows::core::Error) -> u32 {
    // What:     `error.code().0` is the signed 32-bit HRESULT; masking keeps the low 16 bits.
    // Why:      `ERROR_IO_PENDING` and the pipe codes are supplied as plain Win32 numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (error.code as number) & 0xffff;
    // ```
    return (error.code().0 as u32) & 0xFFFF;
}

/// What:
///     `remaining_millis` returns the whole milliseconds left until `deadline`,
///     or nothing once it has passed.
/// Why:
///     Win32 waits take a bounded `u32` millisecond count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remainingMillis(deadline: number): number | undefined {
///   const left = deadline - performance.now();
///   return left <= 0 ? undefined : Math.min(Math.floor(left), 0xffffffff);
/// }
/// ```
pub(crate) fn remaining_millis(deadline: Instant) -> Option<u32> {
    // What:     `now` reads the monotonic clock at this moment.
    // Why:      The wait is the distance from now to the deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = performance.now();
    // ```
    let now: Instant = Instant::now();
    // What:     `if now >= deadline` checks whether the deadline has already passed.
    // Why:      A passed deadline is no wait at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (now >= deadline) return undefined;
    // ```
    if now >= deadline {
        // What:     `None` reports no time left.
        // Why:      The caller treats it as a timeout before starting the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     `left` is the nonnegative time remaining.
    // Why:      `saturating_duration_since` never underflows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = deadline - now;
    // ```
    let left: std::time::Duration = deadline.saturating_duration_since(now);
    // What:     `u32::try_from(left.as_millis()).unwrap_or(u32::MAX)` narrows and caps the wait.
    // Why:      Win32 takes a 32-bit millisecond count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(left, 0xffffffff);
    // ```
    return Some(u32::try_from(left.as_millis()).unwrap_or(u32::MAX));
}
