//! What:
//!     Formats a moment as ISO 8601 with the local offset,
//!     as today's
//!     `isoWithOffset` writes a record's `createdAt`.
//! Why:
//!     A provider record names the moment its create began in the machine's local time,
//!     and a later sweep parses that text back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/iso-with-offset.ts
//! ```

/// Import the instant type the crate reads and prints moments with.
/// What:
///     `jiff::Timestamp` is one instant on the world clock,
/// to the nanosecond.
///     Its sibling `std::time::SystemTime` cannot be printed in a local calendar.
/// Why:
///     Callers hold the moment they wrote the record at as a `Timestamp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Date.
/// ```
use jiff::Timestamp;

/// Import the platform calendar call that splits an epoch second into local fields.
/// What:
///     `libc::localtime_r` fills a `libc::tm` with the local calendar.
/// parts and the west-or-east offset,
///     using the `TZ` the process was started with.
///     Its sibling `libc::gmtime_r` gives UTC fields only.
/// Why:
///     Node's `Date` methods read the same local zone,
/// so today's offset must match.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const offsetMinutes = -date.getTimezoneOffset();
/// ```
use libc::{
    localtime_r,
    tm as LocalCalendar,
};

/// Minutes in one hour,
/// for the local offset,
/// copied from `MINUTES_PER_HOUR` in `package/mvm/cli/src/backend/iso-with-offset.ts:12`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MINUTES_PER_HOUR = 60;
/// ```
const MINUTES_PER_HOUR: i64 = 60;

/// Seconds in one minute,
/// so the offset's seconds become minutes as JavaScript's `getTimezoneOffset` reports them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.getTimezoneOffset() is in minutes.
/// ```
const SECONDS_PER_MINUTE: i64 = 60;

/// Format one moment as ISO 8601 with the local offset.
/// What:
///     `pub(crate) fn iso_with_offset(moment: Timestamp) -> String` answers
///     `YYYY-MM-DDTHH:MM:SS+HH:MM` in this machine's time zone,
///     with the sign of the offset from UTC.
///     Its sibling is today's `isoWithOffset(date)`.
/// Why:
///     The record's `createdAt` field carries this shape and today's program parses it back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isoWithOffset(date: Date): string { const offsetMinutes = -date.getTimezoneOffset(); const sign = offsetMinutes >= 0 ? '+' : '-'; const hours = Math.floor(Math.abs(offsetMinutes) / 60); const minutes = Math.abs(offsetMinutes) % 60; return `${String(date.getFullYear()).padStart(4, '0')}-${...}T${...}${sign}${String(hours).padStart(2, '0')}:${String(minutes).padStart(2, '0')}`; }
/// ```
pub(crate) fn iso_with_offset(moment: Timestamp) -> String {
    // What: the instant as whole seconds since 1970, the unit the platform calendar call takes.
    // Why:  the text prints whole seconds, as ISO 8601 without fractions does.
    let seconds: i64 = moment.as_second();
    // What: zeroed storage the calendar call fills.
    // Why:  the platform call expects writable storage of its own struct.
    let mut calendar: LocalCalendar = unsafe { std::mem::zeroed() };
    // What: the calendar call's answer, this address or null on failure.
    // Why:  a null answer means the platform holds no fields to print.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = localtime(seconds);
    // ```
    let filled = unsafe { localtime_r(&raw const seconds, &raw mut calendar) };
    // What: a failed split of a moment inside every calendar.
    // Why:  jiff's Timestamp spans only years -9999 to 9999, which every localtime_r handles.
    assert!(
        !filled.is_null(),
        "a Timestamp is inside localtime_r's calendar"
    );
    // What: the local offset from UTC in minutes, east positive.
    // Why:  today's Date reports the same offset negated as minutes west of UTC.
    let offset_minutes: i64 = calendar.tm_gmtoff / SECONDS_PER_MINUTE;
    // What: the sign of that offset.
    // Why:  ISO 8601 writes `+` east of UTC and `-` west of it.
    let sign: char = if offset_minutes >= 0 { '+' } else { '-' };
    // What: the offset without its sign, in minutes.
    // Why:  hours and minutes print unsigned after the sign.
    let magnitude: i64 = offset_minutes.abs();
    // What: the padded local date and time with the offset.
    // Why:  today's record text carries this exact shape.
    return format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
        calendar.tm_year + 1900,
        calendar.tm_mon + 1,
        calendar.tm_mday,
        calendar.tm_hour,
        calendar.tm_min,
        calendar.tm_sec,
        magnitude / MINUTES_PER_HOUR,
        magnitude % MINUTES_PER_HOUR
    );
}
