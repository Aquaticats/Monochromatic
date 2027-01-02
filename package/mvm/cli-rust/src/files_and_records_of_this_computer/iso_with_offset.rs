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

/// A moment in time.
use jiff::Timestamp;
/// The time zone this computer is set to.
use jiff::tz::TimeZone;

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
/// function isoWithOffset(date: Date): string { ... }
/// ```
pub(crate) fn iso_with_offset(moment: Timestamp) -> String {
    return moment
        .to_zoned_datetime(TimeZone::system())
        .strftime("%Y-%m-%dT%H:%M:%S%:z")
        .to_string();
}
